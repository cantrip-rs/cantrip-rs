use cantrip_api::*;
use cantrip_mechanics::{morph, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create X 1/1 red Goblin creature tokens" (CR 111.1), X the one chosen for its morph cost.
fn x_goblins(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::GOBLIN, item.counted)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{X}{X}{R}")), "Morph {X}{X}{R}")],
    abilities: &[triggered(triggers::THIS_TURNED_FACE_UP, x_goblins, "When this creature is turned face up, create X 1/1 red Goblin creature tokens.")
        .counted_by(morph::x_paid_to_turn_it_up)],
    ..oracle::WARBREAK_TRUMPETER
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];
