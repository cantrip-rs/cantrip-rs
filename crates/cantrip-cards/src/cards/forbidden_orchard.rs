use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Whenever you tap this land for mana" (CR 106.12, 106.12a): tapped for mana by the ability's controller.
fn you_tap_this_for_mana(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match *event {
        Event::TappedForMana { permanent, player, .. } if permanent == source && player == q.controller(source) => Fired::about(Target::Object(permanent)),
        _ => None,
    }
}

/// "Target opponent creates a 1/1 colorless Spirit creature token." (CR 111.1, 608.2b)
fn the_opponent_creates_a_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    tokens::create(g, opponent, &tokens::SPIRIT_1_1_COLORLESS, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        // It has a target, so it is no mana ability (CR 605.1b) and waits on the stack.
        triggered(
            when(EventMask::TAPPED_FOR_MANA, you_tap_this_for_mana),
            the_opponent_creates_a_spirit,
            "Whenever you tap this land for mana, target opponent creates a 1/1 colorless Spirit creature token.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::FORBIDDEN_ORCHARD
};

pub static EXTRA: &[&CardDef] = &[&tokens::SPIRIT_1_1_COLORLESS];
