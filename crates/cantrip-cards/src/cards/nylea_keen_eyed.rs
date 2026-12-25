use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, devotion, effects, top_of_library};
use cantrip_oracle as oracle;

const BIN: Question = Question::new(
    "PutTopIntoGraveyard",
    "put it into your graveyard?",
    "The card you revealed stays on top of your library if you don't",
    "Put it into your graveyard",
    "Leave it on top",
);

/// "Creature spells you cast cost {1} less to cast." (CR 601.2f).
fn creature_spells_cost_1_less(
    q: &dyn Query,
    source: ObjectId,
    player: PlayerId,
    costed: Costed,
    _: &[Target],
) -> CostDelta {
    cost_reduction::spells_you_cast(q, source, player, costed, CardType::Creature, 1)
}

/// "Reveal the top card of your library. If it's a creature card, put it into your hand. Otherwise, you may put it into your
/// graveyard." (CR 701.20a, 400.3.) A creature card goes to the hand as it is revealed, with no question; any other card stays
/// on top unless the player chooses the graveyard. An empty library reveals nothing.
fn reveal_the_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else {
        return Ok(());
    };
    g.reveal(you, &[top]);
    if g.chars(top).is(CardType::Creature) {
        g.return_to_hand_revealed(&[top]);
        return Ok(());
    }
    if effects::ask_may(g, you, item.object, Purpose::Ask(&BIN))? {
        g.put_into_graveyard(&[top]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[devotion::not_a_creature_below::<{ 1 << Color::Green as u8 }, 5>(
        "As long as your devotion to green is less than five, Nylea isn't a creature.",
    )],
    abilities: &[ability(cost("{2}{G}"), reveal_the_top_card, "{2}{G}: Reveal the top card of your library. If it's a creature card, put it into your hand. Otherwise, you may put it into your graveyard.")],
    cost_changes: &[creature_spells_cost_1_less],
    ..oracle::NYLEA_KEEN_EYED
};
