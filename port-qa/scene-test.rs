pub mod lettering_workspace;
mod lettering_ink;
mod lettering_regions;
mod lettering_fiducials;
mod lettering_markerless;
#[cfg(test)]
mod tests {
    use anyhow::Result;
    use image::{Rgba, RgbaImage, ImageFormat};
    use koharu_scene::{Content, Edit, Hash, LayerId, Meta, PageId, Session};
    use serde_json::json;
    use std::{io::Cursor, path::PathBuf};

    use super::lettering_workspace::{lettering_workspace_render as render, lettering_workspace_regions as regions, lettering_workspace_return as returned, LetteringLayout};

    const ART: Rgba<u8> = Rgba([97, 112, 127, 255]);
    const OLD: Rgba<u8> = Rgba([0, 0, 0, 255]);
    const CLEAN: Rgba<u8> = Rgba([181, 141, 101, 255]);
    const WHITE: Rgba<u8> = Rgba([255, 255, 255, 255]);

    struct Setup {
        _dir: tempfile::TempDir,
        path: PathBuf,
        src: RgbaImage,
        donor: RgbaImage,
        session: Session,
        page: PageId,
        a: LayerId,
        b: LayerId,
    }

    fn setup() -> Result<Setup> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("roundtrip.khr");
        let mut session = Session::create(&path, Meta::default())?;
        let mut src = RgbaImage::from_pixel(120, 96, ART);
        src.put_pixel(11, 11, OLD);
        src.put_pixel(60, 12, OLD);
        let mut png = Cursor::new(Vec::new());
        src.write_to(&mut png, ImageFormat::Png)?;
        let png = png.into_inner();
        let hash = Hash::of(&png);
        session.apply(Edit {
            label: "synthetic page fixture".into(),
            ops: serde_json::from_value(json!([
                {"op":"add_file","bytes":png},
                {"op":"add_page","id":"$p","index":0,"background":hash},
                {"op":"add_layer","id":"$a","page":"$p","index":0,"layer":{"kind":"block", "name":"A", "source":{"content":"甲"},"translation":{"content":"OLD A"}}},
                {"op":"add_layer","id":"$b","page":"$p","index":1,"layer":{"kind":"block", "name":"B", "source":{"content":"乙"},"translation":{"content":"OLD B"}}},
                {"op":"write_pixels","layer":"$a.mask","pixels":vec![255;18*18],"rect":{"x":8,"y":8,"width":18,"height":18}},
                {"op":"write_pixels","layer":"$b.mask","pixels":vec![255;18*18],"rect":{"x":56,"y":8,"width":18,"height":18}},
                {"op":"write_pixels","layer":"$a.cleanup","pixels":CLEAN.0.repeat(18*18),"rect":{"x":8,"y":8,"width":18,"height":18}},
                {"op":"write_pixels","layer":"$b.cleanup","pixels":CLEAN.0.repeat(18*18),"rect":{"x":56,"y":8,"width":18,"height":18}}
            ]))?,
        })?;
        let page = session.project().pages().next().unwrap().id;
        let p = session.project();
        let blocks = p.blocks(page)?;
        let a = blocks[0].0;
        let b = blocks[1].0;
        let mut donor = RgbaImage::from_pixel(120, 96, WHITE);
        // This component starts within A and extends well beyond its mask.
        for y in 17..20 { for x in 20..34 { donor.put_pixel(x,y,OLD); } }
        for y in 17..21 { for x in 64..68 { donor.put_pixel(x,y,OLD); } }
        for y in 66..70 { for x in 81..85 { donor.put_pixel(x,y,Rgba([190, 40, 70, 255])); } }
        Ok(Setup { _dir:dir, path, src, donor, session, page, a, b })
    }

    fn apply(session: &mut Session, layout: LetteringLayout) -> Result<()> {
        session.apply(Edit {label:"lettering transaction".into(),ops:layout.ops})?;
        Ok(())
    }

    fn value(session: &Session, layer: LayerId) -> Result<(Option<String>,bool)> {
        let p = session.project();
        let Content::Block(block) = &p.layer(layer)?.content else { panic!("not a block") };
        Ok((block.translation.as_ref().map(|x|x.content.text()),block.cleanup.visible))
    }

    #[test]
    fn native_base_repair_stays_under_ink_after_reapply_reset_and_reopen() -> Result<()> {
        use super::lettering_workspace::{lettering_workspace_edit_base, lettering_workspace_reset};
        use koharu_scene::Rect;
        let Setup { mut session, page, a, donor, path, _dir, .. } = setup()?;
        let original = session.project().page(page)?.background.unwrap().file;
        let (repair, add) = lettering_workspace_edit_base(&session,page,"Native repair")?;
        assert_eq!(add.len(),1);
        session.apply(Edit{label:"Edit base".into(), ops:add})?;
        let paint = Rgba([230,80,110,255]);
        session.apply(Edit{label:"Native Brush".into(),ops:vec![
            koharu_scene::Op::WritePixels{layer:repair.into(),
                rect:Rect{x:10,y:10,width:30,height:12},pixels:paint.0.repeat(30*12)}]})?;
        let base_pixels = session.pixels(repair, Rect{x:10,y:10,width:30,height:12})?;
        let mut a_ctrl = regions(&session,page)?.into_iter().find(|r|r.id==a.to_string()).unwrap();
        let layout = render(&session,page,&donor,&[],"Test")?;
        assert_eq!(layout.preview[(11,11)],paint,"manual repair is above automatic cleanup");
        assert_eq!(layout.preview[(30,18)],OLD,"manual repair is below moved glyphs");
        apply(&mut session,layout)?;
        assert_eq!(lettering_workspace_edit_base(&session,page,"Native repair")?.0,repair);
        assert!(lettering_workspace_edit_base(&session,page,"Native repair")?.1.is_empty());
        session.apply(Edit{label:"Native eraser".into(),ops:vec![
            koharu_scene::Op::WritePixels{layer:repair.into(),rect:Rect{x:11,y:11,width:1,height:1},pixels:vec![0;4]}]})?;
        a_ctrl.dx = 6;
        let updated = render(&session,page,&donor,&[a_ctrl],"Test")?;
        assert_eq!(updated.preview[(11,11)],CLEAN,"erasing repair reveals Koharu clean-up");
        assert_eq!(updated.preview[(12,11)],paint,"neighboring native paint stays");
        assert_eq!(updated.preview[(36,18)],OLD,"moved lettering remains above native repair");
        apply(&mut session,updated)?;
        let reset = lettering_workspace_reset(&session,page)?;
        session.apply(Edit{label:"Reset lettering only".into(),ops:reset})?;
        assert!(session.project().page(page)?.layers.iter().any(|layer|layer.id==repair));
        assert!(returned(&session,page)?.is_none());
        assert_eq!(session.project().page(page)?.background.unwrap().file,original);
        let edited = session.pixels(repair,Rect{x:10,y:10,width:30,height:12})?;
        assert_ne!(edited,base_pixels);
        drop(session);
        let reopened = Session::open(&path,Meta::default())?;
        assert_eq!(reopened.pixels(repair,Rect{x:10,y:10,width:30,height:12})?,edited);
        Ok(())
    }

    #[test]
    fn marked_full_page_registration_reaches_scene_composition_and_saves_raw_input() -> Result<()> {
        let Setup { mut session, page, donor, .. } = setup()?;
        let framed = crate::lettering_fiducials::frame_lettering_sheet(&donor);
        let mut offset = RgbaImage::from_pixel(framed.width() + 8, framed.height() + 10, WHITE);
        image::imageops::replace(&mut offset,&framed,5,6);
        let plain = render(&session,page,&donor,&[],"Unmarked")?;
        let marked = render(&session,page,&offset,&[],"Marked")?;
        assert_eq!(plain.preview,marked.preview,"registration is applied before glyph placement, and no marks become ink");
        apply(&mut session,marked)?;
        assert_eq!(returned(&session,page)?.unwrap(),offset,"original returned pixels remain editable");
        Ok(())
    }

    fn manual_link(
        mut base: super::lettering_workspace::LetteringRegion,
        id: &str,
        sources: &[LayerId],
        bbox: (u32,u32,u32,u32),
    ) -> super::lettering_workspace::LetteringRegion {
        base.id = format!("manual-{id}");
        base.source_ids = sources.iter().map(ToString::to_string).collect();
        (base.x,base.y,base.width,base.height) = bbox;
        base
    }

    #[test]
    fn merged_regions_share_one_transform_and_reopen_with_linked_masks() -> Result<()> {
        let Setup { mut session,page,a,b,donor,path,_dir,.. } = setup()?;
        let controls=regions(&session,page)?;
        let mut merged=manual_link(controls[0].clone(),"2c56ce35-624c-4637-a0ee-57bb7b5fc2e7",&[a,b],(8,8,67,18));
        merged.dx=8;
        merged.dy=4;
        let got=render(&session,page,&donor,&[merged.clone()],"Merge")?;
        assert_eq!(got.preview[(30,22)], OLD);
        assert_eq!(got.preview[(73,23)], OLD);
        assert_ne!(got.preview[(22,17)], OLD,"does not leave the old translated position pasted");
        assert_eq!(got.preview[(11,11)], CLEAN);
        assert_eq!(got.preview[(60,12)], CLEAN);
        assert_eq!(got.regions.iter().filter(|r|r.superseded).count(),2);
        apply(&mut session,got)?;
        drop(session);
        let mut reopened=Session::open(&path,Meta::default())?;
        let loaded=regions(&reopened,page)?;
        assert_eq!(loaded.iter().filter(|r|r.superseded).count(),2);
        assert_eq!(loaded.iter().find(|r|r.id==merged.id).unwrap().source_ids, merged.source_ids);
        let back=loaded.into_iter().filter(|r|r.id!=merged.id).collect::<Vec<_>>();
        let restored=render(&reopened,page,&donor,&back,"Restore")?;
        assert!(!restored.regions.iter().any(|r|r.superseded));
        assert_eq!(restored.preview[(22,17)], OLD);
        apply(&mut reopened,restored)?;
        Ok(())
    }

    #[test]
    fn disjoint_merge_moves_its_own_letters_but_not_the_free_ink_in_between() -> Result<()> {
        use super::lettering_workspace::DonorBounds;
        let Setup { session,page,a,b,mut donor,.. }=setup()?;
        for y in 12..15 { for x in 44..48 { donor.put_pixel(x,y,OLD); } }
        let controls=regions(&session,page)?;
        let mut merged=manual_link(controls[0].clone(),"a9d153d2-d7c4-40af-891f-c6aa72131cd2",&[a,b],(8,8,67,18));
        merged.anchors=vec![DonorBounds{x:8,y:8,width:18,height:18}, DonorBounds{x:56,y:8,width:18,height:18}];
        merged.dy=10;
        let got=render(&session,page,&donor,&[merged],"Disjoint merge")?;
        assert_eq!(got.preview[(45,13)],OLD,"free ink between merged anchors stays put");
        assert_ne!(got.preview[(45,23)],OLD,"must not move unrelated free ink with a distant merge");
        assert_eq!(got.preview[(28,28)],OLD,"the linked glyph is moved whole, beyond its sampling area");
        Ok(())
    }

    #[test]
    fn split_keeps_whole_glyphs_and_protects_excluded_half_of_native_cleanup() -> Result<()> {
        let Setup { mut session,page,a,mut donor,.. }=setup()?;
        for y in 10..13 { for x in 10..14 { donor.put_pixel(x,y,OLD); } }
        let all=regions(&session,page)?;
        let a_row=all.iter().find(|r| r.id==a.to_string()).unwrap().clone();
        let mut left=manual_link(a_row.clone(),"6b87d566-e9cf-4d81-ac9d-8e954aadbe9d",&[a],(8,8,9,18));
        let mut right=manual_link(a_row,"6bb6ca46-af53-4daa-9c8b-0fe02c30ec00",&[a],(17,8,17,18));
        left.enabled=false;
        right.dy=9;
        let got=render(&session,page,&donor,&[left.clone(),right.clone()],"Split")?;
        assert_eq!(got.preview[(11,11)],OLD,"unselected half retained");
        assert_eq!(got.preview[(31,27)],OLD,"selected full glyph moved beyond native mask");
        assert_ne!(got.preview[(31,18)],OLD);
        assert_eq!(got.regions.iter().filter(|r|r.superseded).count(),1);
        apply(&mut session,got)?;
        for row in [&mut left,&mut right] {row.enabled=false;}
        let disabled=render(&session,page,&donor,&[left,right],"Both excluded")?;
        apply(&mut session,disabled)?;
        assert_eq!(value(&session,a)?.0.as_deref(),Some("OLD A"),"when neither split applies the full native translation is restored");
        Ok(())
    }

    #[test]
    fn regroup_cannot_hide_a_missing_source_layer_or_trust_forged_derived_state() -> Result<()> {
        let Setup { session,page,donor,.. }=setup()?;
        let mut native=regions(&session,page)?[0].clone();
        native.superseded=true;
        let got=render(&session,page,&donor,&[native.clone()],"Derived is ignored")?;
        assert!(!got.regions.iter().any(|r|r.superseded));
        let missing: LayerId="a306e74b-0593-4657-8c0f-2806c41cd417".parse().unwrap();
        let forged=manual_link(native,"0b47c738-6416-4b42-9c36-b11c2ada1670",&[missing],(7,7,10,10));
        assert!(render(&session,page,&donor,&[forged],"Invalid link").is_err());
        Ok(())
    }

    #[test]
    fn preview_and_commit_exclude_b_and_preserve_original_layer() -> Result<()> {
        let Setup { mut session, page, a, b, donor, src, .. }=setup()?;
        let original = session.project().page(page)?.background.unwrap().file;
        let before_b = value(&session,b)?;
        let mut edit_b = regions(&session,page)?.into_iter().find(|x|x.id==b.to_string()).unwrap();
        edit_b.enabled=false;
        let layout = render(&session,page,&donor,&[edit_b],"Test")?;
        assert_eq!(layout.preview.get_pixel(11,11), &CLEAN);
        assert_eq!(layout.preview.get_pixel(30,18), &OLD, "does not clip A's ink outside its mask");
        assert_eq!(layout.preview.get_pixel(60,12), &OLD, "B's old lettering stays");
        assert_eq!(layout.preview.get_pixel(65,18), &src[(65,18)], "B's donor ink isn't drawn");
        let loose=layout.preview[(82,67)];
        assert!(loose[0]>150 && loose[0]>loose[2]+50 && loose[2]>loose[1], "colored loose ink survives de-matting: {loose:?}");
        assert_eq!(value(&session,a)?.0.as_deref(), Some("OLD A"), "preview isn't committed");
        assert_eq!(returned(&session,page)?,None);
        apply(&mut session,layout)?;
        assert_eq!(value(&session,a)?.0,None);
        assert_eq!(value(&session,b)?,before_b);
        let project = session.project();
        let found = project.page(page)?;
        assert_eq!(found.background.unwrap().file,original);
        let group=found.layers.iter().find(|x|matches!(x.content,Content::Group(_))).unwrap();
        assert!(group.children.iter().filter(|l| matches!(l.content,Content::Raster(_))).count()>=2);
        assert!(matches!(group.children[0].content,Content::Image(_)));
        assert!(!group.children[0].visible);
        Ok(())
    }

    #[test]
    fn transforms_persist_and_same_session_undo_restores_then_redo_reapplies() -> Result<()> {
        let Setup { mut session, page, a, b, donor, path, _dir, .. }=setup()?;
        let initial = render(&session,page,&donor,&[],"Test")?;
        assert_eq!(initial.preview.get_pixel(30,18),&OLD);
        let unchanged = initial.preview[(82,67)];
        apply(&mut session,initial)?;
        let mut controls=regions(&session,page)?;
        for c in &mut controls {
            if c.id==a.to_string() { c.dx=20; c.dy=16; c.scale=1.5; c.fill=Some("#217ac3".into()); }
            if c.id==b.to_string() { c.enabled=false; }
        }
        let moved=render(&session,page,&donor,&controls,"Test")?;
        assert_ne!(moved.preview.get_pixel(30,18),&OLD);
        let blue_coords:Vec<_>=moved.preview.enumerate_pixels().filter(|(_,_,p)| p[2]>156 && p[0]<64 && p[1]>104 && p[1]<151).map(|(x,y,_)|(x,y)).collect();
        assert!(blue_coords.len()>=15, "blue glyph pixels: {}",blue_coords.len());
        assert!(blue_coords.iter().all(|&(x,y)|x>33&&y>27));
        assert_eq!(moved.preview[(82,67)], unchanged, "unassigned lettering does not move with A");
        apply(&mut session,moved)?;
        assert_eq!(value(&session,b)?.0.as_deref(),Some("OLD B"));
        assert!(session.undo()?.is_some());
        assert_eq!(value(&session,b)?.0,None);
        assert_eq!(regions(&session,page)?.into_iter().find(|c|c.id==a.to_string()).unwrap().scale,1.0);
        assert!(session.redo()?.is_some());
        assert_eq!(value(&session,b)?.0.as_deref(),Some("OLD B"));
        drop(session);
        let mut reopened=Session::open(&path,Meta::default())?;
        assert_eq!(returned(&reopened,page)?.as_ref(),Some(&donor));
        let persisted=regions(&reopened,page)?;
        let control=persisted.iter().find(|c|c.id==a.to_string()).unwrap();
        assert_eq!((control.dx,control.dy,control.scale,control.fill.as_deref()),(20,16,1.5,Some("#217ac3")));
        assert!(!persisted.iter().find(|c|c.id==b.to_string()).unwrap().enabled);
        assert_eq!(value(&reopened,b)?.0.as_deref(), Some("OLD B"));
        assert!(reopened.undo()?.is_none(),"Scene intentionally does not persist the undo history");
        Ok(())
    }

    #[test]
    fn synthetic_022_white_ink_on_dark_matte_has_no_rectangular_donor_halo() -> Result<()> {
        let Setup { session,page,a,.. }=setup()?;
        let mut donor=RgbaImage::from_pixel(120,96,WHITE);
        for y in 8..28 { for x in 8..28 { donor.put_pixel(x,y,Rgba([18,18,18,255])); }}
        for y in 12..22 { for x in 16..19 { donor.put_pixel(x,y,WHITE); }}
        let mut first=regions(&session,page)?.into_iter().find(|c|c.id==a.to_string()).unwrap();
        first.polarity="lightOnDark".into();
        let output=render(&session,page,&donor,&[first],"Dark card")?;
        assert_eq!(output.preview[(17,16)],WHITE);
        assert_eq!(output.preview[(11,12)],CLEAN);
        assert_eq!(output.preview[(27,26)],ART);
        Ok(())
    }

    #[test]
    fn invalid_region_or_unsupported_option_neither_mutates_nor_persists() -> Result<()> {
        let Setup { session,page,a,donor,.. }=setup()?;
        let initial=session.project();
        let mut control=regions(&session,page)?.into_iter().find(|c|c.id==a.to_string()).unwrap();
        control.outline_width=17;
        assert!(render(&session,page,&donor,&[control.clone()],"Test").is_err());
        control.outline_width=2;
        control.id="stale".into();
        assert!(render(&session,page,&donor,&[control],"Test").is_err());
        assert_eq!(session.project(),initial);
        assert_eq!(returned(&session,page)?,None);
        Ok(())
    }
}


#[cfg(test)]
mod overlap {
    use anyhow::Result;
    use image::{Rgba,RgbaImage,ImageFormat};
    use koharu_scene::{Content,Edit,Hash,Meta,Session,Tile};
    use serde_json::json;
    use std::io::Cursor;
    use super::lettering_workspace::{lettering_workspace_regions as regions,lettering_workspace_render as render};
    #[test]
    fn excluded_mask_protects_its_overlap_from_cleanup() -> Result<()> {
        let dir=tempfile::tempdir()?;
        let mut session=Session::create(dir.path().join("overlap.khr"),Meta::default())?;
        let mut src=RgbaImage::from_pixel(64,64,Rgba([80,120,160,255]));
        src.put_pixel(23,14,Rgba([0,0,0,255]));
        let mut png=Cursor::new(vec![]);
        src.write_to(&mut png,ImageFormat::Png)?;
        let bytes=png.into_inner();
        session.apply(Edit {label:"synthetic overlapping blocks".into(),ops:serde_json::from_value(json!([
            {"op":"add_file","bytes":bytes},
            {"op":"add_page","id":"$p","index":0,"background":Hash::of(&bytes)},
            {"op":"add_layer","id":"$a","page":"$p","index":0,"layer":{"kind":"block","name":"A","source":{"content":"甲"}}},
            {"op":"add_layer","id":"$b","page":"$p","index":1,"layer":{"kind":"block","name":"B","source":{"content":"乙"}}},
            {"op":"write_pixels","layer":"$a.mask","pixels":vec![255;18*18],"rect":{"x":8,"y":8,"width":18,"height":18}},
            {"op":"write_pixels","layer":"$b.mask","pixels":vec![255;18*18],"rect":{"x":22,"y":8,"width":18,"height":18}},
            {"op":"write_pixels","layer":"$a.cleanup","pixels":vec![255;18*18*4],"rect":{"x":8,"y":8,"width":18,"height":18}}
        ]))?})?;
        let page=session.project().pages().next().unwrap().id;
        let mut donor=RgbaImage::from_pixel(64,64,Rgba([255;4]));
        for y in 13..16 {for x in 11..15 {donor.put_pixel(x,y,Rgba([0,0,0,255]));}}
        let controls = regions(&session,page)?;
        let mut a=controls.iter().find(|r|r.name=="A").unwrap().clone();
        let mut b=controls.iter().find(|r|r.name=="B").unwrap().clone();
        a.dx=12; // now every ink pixel falls inside the excluded B mask
        b.enabled=false;
        let output=render(&session,page,&donor,&[a,b],"Overlap")?;
        assert_eq!(output.preview[(12,12)],Rgba([255;4]),"selected A does clean");
        assert_eq!(output.preview[(23,14)],src[(23,14)],"excluded B still has old black ink inside A∩B");
        assert_eq!(output.preview[(24,14)],src[(24,14)],"A ink cannot move over the protected overlap");
        session.apply(Edit{label:"protected overlap".into(),ops:output.ops})?;
        let p=session.project();
        let found=p.page(page)?;
        let group=found.layers.iter().find(|l|matches!(l.content,Content::Group(_))).unwrap();
        assert_eq!(group.children.len(),2,"hidden donor and protected cleanup; no fully protected A ink layer");
        let cleaning=session.tiles(group.children[1].id,None)?;
        let pixel = |x:usize,y:usize| {
            cleaning.tiles.iter().find_map(|tile| {
                let tx = tile.x as isize * Tile::SIZE as isize + cleaning.offset.x as isize;
                let ty = tile.y as isize * Tile::SIZE as isize + cleaning.offset.y as isize;
                let (lx,ly)=(x as isize-tx,y as isize-ty);
                ((0..Tile::SIZE as isize).contains(&lx)&&(0..Tile::SIZE as isize).contains(&ly))
                    .then(||tile.pixels[(ly as usize * Tile::SIZE as usize + lx as usize)*4+3])
            }).unwrap_or(0)
        };
        assert_eq!(pixel(12,12),255);
        assert_eq!(pixel(23,14),0,"committed cleanup raster retains protected transparent pixel");
        Ok(())
    }
}