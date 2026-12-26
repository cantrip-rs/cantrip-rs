use cantrip_api::*;
use cantrip_mechanics::{lands, poison, targets, tokens, triggers};
use cantrip_oracle as oracle;

fn investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::investigate(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, investigate, "When this creature enters, investigate."),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::you_sacrifice_a_subtype::<{ lands::sub(Subtype::Clue) }>),
            poison::target_player_gets::<2>, "Whenever you sacrifice a Clue, target opponent gets two poison counters.")
            .targets(&[targets::OPPONENT]),
    ],
    ..oracle::PERSUASIVE_INTERROGATORS
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
