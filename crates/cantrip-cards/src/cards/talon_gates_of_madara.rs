use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::target_creature_phases_out, "When this land enters, up to one target creature phases out.")
            .targets(&[targets::CREATURE.optional()]),
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        lands::ANY_COLOR_FOR_ONE,
        ability(cost("{4}"), effects::return_this_card_to_battlefield, "{4}: Put this card from your hand onto the battlefield.").from(ZoneKind::Hand),
    ],
    ..oracle::TALON_GATES_OF_MADARA
};
