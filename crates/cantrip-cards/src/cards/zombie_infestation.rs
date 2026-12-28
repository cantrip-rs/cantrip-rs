use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Discard two cards: Create a 2/2 black Zombie creature token." (CR 602.2, 701.9, 111.1): the two discards are the cost, paid as the
/// ability goes on the stack, and the token is created as it resolves. The Zombie is `tokens::ZOMBIE`, listed in `EXTRA`.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        discard_cards(2),
        tokens::create_zombies::<1>,
        "Discard two cards: Create a 2/2 black Zombie creature token.",
    )],
    ..oracle::ZOMBIE_INFESTATION
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
