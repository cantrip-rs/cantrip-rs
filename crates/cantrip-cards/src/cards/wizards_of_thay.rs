use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, myriad};
use cantrip_oracle as oracle;

/// "You may cast sorcery spells as though they had flash" (CR 601.3b, 702.8a): its controller's, from whatever zone they cast them
/// from.
fn sorcery_you_cast(q: &dyn Query, asker: &Asker, spell: ObjectId, caster: PlayerId) -> bool {
    caster == asker.controller && q.chars(spell).is(CardType::Sorcery)
}

pub static CARD: CardDef = CardDef {
    abilities: &[myriad::TRIGGER],
    delayed: &[myriad::EXILE],
    cost_changes: &[cost_reduction::instants_and_sorceries_you_cast_cost_less::<1>],
    flash_rules: &[sorcery_you_cast],
    ..oracle::WIZARDS_OF_THAY
};
