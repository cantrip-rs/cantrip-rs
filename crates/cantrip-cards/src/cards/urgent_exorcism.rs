use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// Target Spirit or enchantment (CR 115.1): a permanent with the Spirit subtype, or one that is an enchantment.
fn spirit_or_enchantment(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::ENCHANTMENT.filter)(q, asker, t) || targets::permanent_of_subtype::<{ lands::sub(Subtype::Spirit) }>(q, asker, t)
}

/// "Destroy target Spirit or enchantment." (CR 115.1, 701.8).
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(spirit_or_enchantment)], effects::destroy_first_target),
    ..oracle::URGENT_EXORCISM
};
