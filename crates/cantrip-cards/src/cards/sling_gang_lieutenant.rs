use cantrip_api::*;
use cantrip_mechanics::{effects, lands, offering::of_subtype, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, create two 1/1 red Goblin creature tokens." (CR 603.6a): the tokens are created as the ability resolves.
///
/// "Sacrifice a Goblin: Target player loses 1 life and you gain 1 life." (CR 119.3, 608.2b): any Goblin you control may be sacrificed,
/// this creature too (CR 701.21a), and the ability does nothing else if its target has left the game.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, tokens::create_goblins::<2>, "When this creature enters, create two 1/1 red Goblin creature tokens."),
        ability(
            sacrifice(1, of_subtype::<{ lands::sub(Subtype::Goblin) }>),
            effects::target_player_loses_n_life_you_gain_n::<1>,
            "Sacrifice a Goblin: Target player loses 1 life and you gain 1 life.",
        )
        .targets(&[targets::PLAYER]),
    ],
    ..oracle::SLING_GANG_LIEUTENANT
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];
