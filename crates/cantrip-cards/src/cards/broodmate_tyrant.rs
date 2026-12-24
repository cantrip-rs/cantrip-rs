use cantrip_api::*;
use cantrip_mechanics::{encore, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, tokens::create_a_dragon_5_5, "When this creature enters, create a 5/5 red Dragon creature token with flying."),
        encore::ability(mana("{5}{B}{R}{G}"), "Encore {5}{B}{R}{G}"),
    ],
    delayed: &[encore::SACRIFICE],
    ..oracle::BROODMATE_TYRANT
};

pub static EXTRA: &[&CardDef] = &[&tokens::DRAGON_5_5];
