use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create a 1/1 black Vampire Knight creature token with lifelink" (CR 111.1): one token under the ability's controller.
fn a_vampire_knight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::VAMPIRE_KNIGHT, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(discard_cards(1)),
        a_vampire_knight,
        "{1}, Discard a card: Create a 1/1 black Vampire Knight creature token with lifelink. Activate only once each turn.",
    )
    .once_each_turn()],
    ..oracle::CALL_THE_BLOODLINE
};

pub static EXTRA: &[&CardDef] = &[&tokens::VAMPIRE_KNIGHT];
