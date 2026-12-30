use cantrip_api::*;
use cantrip_mechanics::{combat, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 1/1 white Cat Soldier creature token with vigilance that's attacking" (CR 508.4): untapped, and attacking the player,
/// planeswalker or battle its controller chooses, not only the one Brimaz attacks. It was never declared as an attacker.
fn create_an_attacking_cat_soldier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cat = g.card_id(&tokens::CAT_SOLDIER);
    combat::create_attacking_of_your_choice(g, item.controller, item.object, cat, 1, false)?;
    Ok(())
}

/// "Create a 1/1 white Cat Soldier creature token with vigilance that's blocking that creature" (CR 509.4): the creature Brimaz
/// blocked, if it is still attacking; if not, the token is created all the same (CR 506.3e). It was never declared as a blocker, so
/// nothing that keeps a creature from blocking stops it (CR 509.4b).
fn create_a_blocking_cat_soldier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(attacker) = item.subject.object() else { return Ok(()) };
    let cat = tokens::sized_values(g, item.object, &tokens::CAT_SOLDIER, (1, 1));
    g.create_token_copies_blocking(&[(cat, attacker)], item.controller)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ATTACKS, create_an_attacking_cat_soldier, "Whenever Brimaz attacks, create a 1/1 white Cat Soldier creature token with vigilance that's attacking."),
        triggered(
            when_asked(EventMask::BLOCKS, triggers::this_blocks_a_creature),
            create_a_blocking_cat_soldier,
            "Whenever Brimaz blocks a creature, create a 1/1 white Cat Soldier creature token with vigilance that's blocking that creature.",
        ),
    ],
    ..oracle::BRIMAZ_KING_OF_ORESKOS
};

pub static EXTRA: &[&CardDef] = &[&tokens::CAT_SOLDIER];
