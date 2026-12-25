use cantrip_api::*;
use cantrip_mechanics::{effects, scry, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "Roll a d4. Scry X, where X is the result." (CR 706.2, 701.22a): below 0 it is 0 (CR 107.1b).
fn focus_beam(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.roll_die(item.controller, 4).result.max(0) as usize;
    scry(g, item.controller, item.object, x)
}

/// "Whenever you roll a die's highest natural result" (CR 706.2): the face it showed, before any modifier, is its highest.
fn you_roll_the_highest_natural_result(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::DieRolled { player, sides, natural, .. } if *player == me.controller && natural == sides => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(YOUR_UPKEEP, focus_beam, "Focus Beam \u{2014} At the beginning of your upkeep, roll a d4. Scry X, where X is the result."),
        triggered(
            when_asked(EventMask::DIE_ROLLED, you_roll_the_highest_natural_result),
            |g, item| effects::draw(g, item, 1),
            "Perfect Illumination \u{2014} Whenever you roll a die's highest natural result, draw a card.",
        ),
    ],
    ..oracle::NETHERESE_PUZZLE_WARD
};
