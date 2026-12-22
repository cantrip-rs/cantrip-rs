use cantrip_api::*;
use cantrip_mechanics::effects::may_draw;
use cantrip_mechanics::{discard_chosen, eternalize, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("Draw", "draw cards equal to this creature's power?", "Its power is worked out as the ability resolves", "Draw", "Don't draw");

/// "When this creature enters, you may draw cards equal to its power. If you do, discard two cards" (CR 603.5, 608.2h, 701.9a): the
/// "may" is asked as the ability resolves. The number is the creature's power then, or as it last was on the battlefield if it has
/// left (CR 113.7a); a power below 0 is 0 (CR 107.1b). "If you do" asks whether the player chose to, whatever came of the draw
/// (CR 118.12): "If you use the ability, you discard two cards regardless of how many cards you draw" (the ruling). So the two are
/// discarded after a draw of one, of none, or one that was replaced, or as many as the hand has (CR 609.3).
fn may_draw_its_power_then_discard_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = targets::power_or_last_known(g, item.object).max(0) as u32;
    if may_draw(g, item.controller, item.object, n, &ASK)? {
        discard_chosen(g, item.controller, item.object, 2)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            may_draw_its_power_then_discard_two,
            "When this creature enters, you may draw cards equal to its power. If you do, discard two cards.",
        ),
        eternalize::ability(
            mana("{5}{U}{U}"),
            "Eternalize {5}{U}{U} ({5}{U}{U}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a 4/4 black Zombie Snake Wizard with no mana cost. Eternalize only as a sorcery.)",
        ),
    ],
    ..oracle::CHAMPION_OF_WITS
};
