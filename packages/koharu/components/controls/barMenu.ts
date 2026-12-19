/** A bar's menu item that picks a value: the chosen one shows as a select's chosen item does, its
 * tick left out, which a list as narrow as its field has no room for. */
export const menuItem =
  'pr-2 data-checked:bg-accent data-checked:text-accent-foreground [&>[data-slot=dropdown-menu-radio-item-indicator]]:hidden'
/** While a menu's list scrolls, its items stop short of the scrollbar, which ScrollArea draws over
 * what it scrolls. */
export const menuGutter =
  '[&_[data-slot=scroll-area][data-has-overflow-y]_[data-slot=scroll-area-content]]:pr-2.5'
/** A bar's menu of such items: as wide as what opens it, wider only for a label that needs it, and no
 * taller than 20rem, which caps the scroll area itself, as the menu's box would only clip it. */
export const menuList = `min-w-fit [&_[data-slot=scroll-area-viewport]]:max-h-[min(20rem,var(--available-height))] ${menuGutter}`
