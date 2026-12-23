use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever one or more players sacrifice one or more creatures, you create a tapped Treasure token. This ability triggers only
/// once each turn." (CR 603.2c, 701.21a, 111.10): the creatures of one sacrifice trigger it once, and it triggers no more than
/// once in a turn for this object. The Treasure is put onto the battlefield tapped by its controller.
fn create_a_tapped_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_tapped_treasure(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        lands::plus_per_subtype_you_control::<{ lands::sub(Subtype::Treasure) }, false, 2, 0>,
        "Evin gets +2/+0 for each Treasure you control.",
    )],
    abilities: &[
        triggers::ward_sacrifice_a_creature("Ward\u{2014}Sacrifice a creature."),
        triggered(triggers::A_PLAYER_SACRIFICES_A_CREATURE, create_a_tapped_treasure,
            "Whenever one or more players sacrifice one or more creatures, you create a tapped Treasure token. This ability triggers only once each turn.")
            .triggers_each_turn(1)
            .once_per_batch(),
    ],
    ..oracle::EVIN_WATERDEEP_OPPORTUNIST
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
