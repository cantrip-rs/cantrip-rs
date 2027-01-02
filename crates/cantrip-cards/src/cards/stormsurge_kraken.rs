use cantrip_api::*;
use cantrip_mechanics::{effects, rampage, statics};
use cantrip_oracle as oracle;

const MAY_DRAW_TWO: Question = Question::new("Draw", "draw two cards?", "", "Draw two", "Don't draw");

/// "You may draw two cards" (CR 121.2b, 121.3): both or neither, asked of the ability's controller as it resolves.
fn may_draw_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_draw(g, item.controller, item.object, 2, &MAY_DRAW_TWO)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // One effect in two layers: the ability it has (CR 613.1f), then the bonus (CR 613.4c, 613.6).
    statics: &[
        static_ability(
            Layer::Ability,
            statics::itself_while_you_control_your_commander,
            statics::grant_delayed_ability,
            "Lieutenant — As long as you control your commander, this creature gets +2/+2 and has \"Whenever this creature becomes blocked, you may draw two cards.\"",
        ),
        static_ability(
            Layer::PtModify,
            statics::itself_while_you_control_your_commander,
            statics::plus_pt::<2, 2>,
            "Lieutenant — As long as you control your commander, this creature gets +2/+2 and has \"Whenever this creature becomes blocked, you may draw two cards.\"",
        )
        .continues(),
    ],
    delayed: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        may_draw_two,
        "Whenever this creature becomes blocked, you may draw two cards.",
    )],
    ..oracle::STORMSURGE_KRAKEN
};
