use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            effects::target_creature_gets::<2, 2>,
            "At the beginning of combat on your turn, target Wolf or Werewolf you control gets +2/+2 until end of turn.",
        )
        .targets(&[targets::WOLF_OR_WEREWOLF_YOU_CONTROL]),
        triggered(
            triggers::AN_OPPONENT_CASTS_THEIR_SECOND_SPELL,
            tokens::create_a_wolf,
            "Whenever an opponent casts their second spell each turn, create a 2/2 green Wolf creature token.",
        ),
    ],
    ..oracle::HOWLING_MOON
};

pub static EXTRA: &[&CardDef] = &[&tokens::WOLF];
