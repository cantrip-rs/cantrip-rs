use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::ARTIFACT_SPELL_YOU_CAST, effects::you_get_energy::<1>, "Whenever you cast an artifact spell, you get {E} (an energy counter)."),
        ability(
            TAP.and(Cost::pay_energy(1)),
            |g, item| effects::target_creature_gets_and_gains_all(g, item, 1, 0, &[Keyword::Trample, Keyword::Haste]),
            "{T}, Pay {E}: Target creature gets +1/+0 and gains trample and haste until end of turn.",
        )
        .targets(&[targets::CREATURE]),
        ability(TAP.and(Cost::pay_energy(3)), |g, item| effects::draw(g, item, 1), "{T}, Pay {E}{E}{E}: Draw a card."),
        ability(
            TAP.and(Cost::pay_energy(5)),
            effects::return_first_target_to_battlefield_tapped,
            "{T}, Pay {E}{E}{E}{E}{E}: Return target artifact card from your graveyard to the battlefield tapped.",
        )
        .targets(&[targets::ARTIFACT_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::DR_MADISON_LI
};
