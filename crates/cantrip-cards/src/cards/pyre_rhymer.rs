use cantrip_api::*;
use cantrip_mechanics::{delayed, lands, mana, triggers::PROWESS};
use cantrip_oracle as oracle;

/// Molten Tide, the prepare spell (CR 723): not a card, only ever a copy cast from exile.
pub static MOLTEN_TIDE: CardDef = CardDef {
    name: "Molten Tide",
    cost: mana("{R}"),
    types: TypeSet::of(&[CardType::Instant]),
    spell: spell(&[], delayed::this_turn_0),
    delayed: &[triggered(
        when_asked(EventMask::TAPPED, mana::you_tap_a_land_type_for_mana::<{ lands::sub(Subtype::Mountain) }>),
        mana::that_player_adds_an_additional::<{ Mana::R as u8 }>,
        "Until end of turn, whenever you tap a Mountain for mana, add an additional {R}.",
    )
    .mana_ability(TriggeredMana::One(Mana::R))],
    text: "Until end of turn, whenever you tap a Mountain for mana, add an additional {R}.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[PROWESS],
    enters: Some(cantrip_mechanics::prepare::enters_prepared),
    prepare: Some(&MOLTEN_TIDE),
    ..oracle::PYRE_RHYMER
};

pub static EXTRA: &[&CardDef] = &[&MOLTEN_TIDE];
