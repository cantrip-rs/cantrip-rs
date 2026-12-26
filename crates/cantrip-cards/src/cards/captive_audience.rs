use cantrip_api::*;
use cantrip_mechanics::{choose, history, tokens, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "Each opponent creates five 2/2 black Zombie creature tokens": the opponents of this enchantment's controller, its owner among them.
fn each_opponent_creates_five_zombies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::each_opponent_creates(g, item, &tokens::ZOMBIE, 5)?;
    Ok(())
}

/// "Choose one that hasn't been chosen" (CR 700.2): `history::mode_not_chosen_before`, whoever controlled it then. The first and second
/// can be chosen with a life total of 4 or less or with no cards in hand (the rulings); with none left the ability is removed from
/// the stack with no effect (CR 603.3c).
static MODES: ModalDef = modes(&[
    mode(
        |g, item| {
            g.set_life_total(item.controller, 4);
            Ok(())
        },
        "Your life total becomes 4.",
    ),
    mode(
        |g, item| {
            g.discard_hand(item.controller);
            Ok(())
        },
        "Discard your hand.",
    ),
    mode(each_opponent_creates_five_zombies, "Each opponent creates five 2/2 black Zombie creature tokens."),
])
.allowed(history::mode_not_chosen_before);

pub static CARD: CardDef = CardDef {
    enters_under: Some(choose::enters_under_an_opponent),
    abilities: &[modal_triggered(
        YOUR_UPKEEP,
        &MODES,
        "At the beginning of your upkeep, choose one that hasn't been chosen \u{2014} Your life total becomes 4; or discard your hand; or each opponent creates five 2/2 black Zombie creature tokens.",
    )],
    ..oracle::CAPTIVE_AUDIENCE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
