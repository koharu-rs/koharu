//! Embeddings.

use std::borrow::Borrow;

use koharu_torch::{Result, Tensor};

#[derive(Debug)]
pub struct Embedding {
    pub ws: Tensor,
}

pub fn embedding<'a, T: Borrow<super::Path<'a>>>(
    vs: T,
    num_embeddings: i64,
    embedding_dim: i64,
) -> Result<Embedding> {
    Ok(Embedding {
        ws: vs
            .borrow()
            .var("weight", &[num_embeddings, embedding_dim])?,
    })
}

impl super::Module for Embedding {
    fn forward(&self, xs: &Tensor) -> Result<Tensor> {
        // No padding index, gradient scaling, or sparse gradients, which only
        // training reads.
        Tensor::embedding(&self.ws, xs, -1, false, false)
    }
}
