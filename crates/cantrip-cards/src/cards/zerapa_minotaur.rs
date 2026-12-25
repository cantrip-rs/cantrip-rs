use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}"),
        effects::this_loses_until_end_of_turn::<{ Keywords::of(&[Keyword::FirstStrike]).0 }>,
        "{2}: This creature loses first strike until end of turn. Any player may activate this ability.",
    )
    .any_player_may_activate()],
    ..oracle::ZERAPA_MINOTAUR
};
