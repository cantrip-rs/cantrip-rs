use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::history;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Draw a card and put two +1/+1 counters on Eshki Dragonclaw" (CR 121.1, 122.1).
fn draw_and_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 1);
    effects::two_plus_one_counters_on_this(g, item)
}

/// Vigilance and trample are core keywords read from its characteristics.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward::<1>("Ward {1} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)"),
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            draw_and_grow,
            "At the beginning of combat on your turn, if you've cast both a creature spell and a noncreature spell this turn, draw a card and put two +1/+1 counters on this creature.",
        )
        .condition(history::you_cast_a_creature_and_a_noncreature_spell_this_turn),
    ],
    ..oracle::ESHKI_DRAGONCLAW
};
