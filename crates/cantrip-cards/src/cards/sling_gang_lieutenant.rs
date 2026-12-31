use cantrip_api::*;
use cantrip_mechanics::{behold, effects, targets, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, tokens::create_goblins::<2>, "When this creature enters, create two 1/1 red Goblin creature tokens."),
        // "Sacrifice a Goblin" is any Goblin permanent, this one included (CR 701.21a).
        ability(sacrifice(1, behold::goblin), effects::target_player_loses_n_life_you_gain_n::<1>, "Sacrifice a Goblin: Target player loses 1 life and you gain 1 life.")
            .targets(&[targets::PLAYER]),
    ],
    ..oracle::SLING_GANG_LIEUTENANT
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];
