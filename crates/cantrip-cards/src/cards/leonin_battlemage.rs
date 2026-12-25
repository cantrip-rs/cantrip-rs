use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::target_creature_gets::<1, 1>, "{T}: Target creature gets +1/+1 until end of turn.")
            .targets(&[targets::CREATURE]),
        triggered(triggers::YOU_CAST_A_SPELL, effects::may_untap_this_if_tapped, "Whenever you cast a spell, you may untap this creature."),
    ],
    ..oracle::LEONIN_BATTLEMAGE
};
