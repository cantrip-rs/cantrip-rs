use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::ExtraLandPlays(1)],
    abilities: &[ability(
        cost("{R}{G}").and(return_to_hand(1, targets::filters::land)),
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Trample]).0 }>,
        "{R}{G}, Return a land you control to its owner's hand: Target creature gains trample until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::MINA_AND_DENN_WILDBORN
};
