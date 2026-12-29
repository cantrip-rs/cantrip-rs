//! "The [ability] cost is equal to its mana cost" (CR 118.7, 601.2f, 602.2b): an activated ability given to a card, its cost
//! the card's own mana cost. The ability is written with a cost of {0} and takes `change` as its own cost change and `payable`
//! as its condition. Cursecloth Wrappings (embalm) and Young Deathclaws (scavenge) print it.

use cantrip_api::*;

/// The ability's own cost change, over a cost of nothing, making its mana that of the card that has it, read as the cost is
/// determined - hybrid, Phyrexian and snow symbols kept, an {X} counting as 0 off the stack (CR 107.3g).
pub fn change(q: &dyn Query, asker: &Asker, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::more_mana(q.mana_cost(asker.source))
}

/// A card with no mana cost (Dryad Arbor) has a cost that can't be paid, since it is based on that mana cost (CR 118.6); no
/// change makes it payable (CR 118.6a), so the ability can't be activated. A cost of {0} (Memnite) is a cost, paid with no mana.
pub fn payable(q: &dyn Query, asker: &Asker) -> bool {
    q.card(q.chars(asker.source).card).has_cost
}
