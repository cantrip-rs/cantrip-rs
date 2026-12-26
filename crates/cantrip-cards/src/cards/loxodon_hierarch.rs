use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, |g, item| effects::gain_life(g, item, 4), "When this creature enters, you gain 4 life."),
        ability(
            cost("{G}{W}").and(SACRIFICE_THIS),
            regenerate::each_creature_you_control,
            "{G}{W}, Sacrifice this creature: Regenerate each creature you control.",
        ),
    ],
    ..oracle::LOXODON_HIERARCH
};
