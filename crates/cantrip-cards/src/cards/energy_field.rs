use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Prevent all damage that would be dealt to you by sources you don't control." (CR 615.1, 109.4, 108.4a, 609.7): the source's
/// controller as the damage would be dealt, as it last existed for one that has left (CR 608.2h).
fn from_a_source_you_dont_control(q: &dyn Query, asker: &Asker, damage: &DamageEvent) -> bool {
    damage.target == Target::Player(asker.controller) && q.controller(damage.source) != asker.controller
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents all damage that would be dealt to you by sources you don't control",
        applies: from_a_source_you_dont_control,
        amount: PreventionAmount::All,
        then: None,
    }],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::a_card_is_put_into_your_graveyard),
        effects::sacrifice_self,
        "When a card is put into your graveyard from anywhere, sacrifice this enchantment.",
    )],
    ..oracle::ENERGY_FIELD
};
