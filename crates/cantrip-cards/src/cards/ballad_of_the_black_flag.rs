use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// I, II, III: "Mill three cards. You may put a historic card from among them into your hand." (CR 701.17, 700.6): the three
/// cards are milled, then the controller may put one historic card (an artifact, a legendary permanent, or a Saga) from among
/// them into hand; the choice is optional and the rest stay in the graveyard. The shared helper does both steps.
fn mill_three_may_take_historic(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::mill_then_may_take_into_hand(g, item.controller, item.object, 3, "historic", triggers::is_historic_chars)?;
    Ok(())
}

/// IV: "Historic spells you cast this turn cost {2} less to cast." (CR 611.2c, 601.2f): the effect is made for the player and
/// lasts the turn whether or not this Saga stays on the battlefield.
fn chapter_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.spells_cost_this_turn(item, item.controller, 0);
    Ok(())
}

/// Each historic spell the player casts costs {2} less (CR 601.2f): an artifact, a legendary permanent, or a Saga, as the spell
/// is cast. Lands are never cast, so they are not reduced.
fn historic_less(q: &dyn Query, _: ObjectId, _: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Spell(spell) if triggers::is_historic_chars(&q.chars(spell)) => CostDelta::less(2),
        _ => CostDelta::NONE,
    }
}

const MILL_TEXT: &str = "I, II, III \u{2014} Mill three cards. You may put a historic card from among them into your hand.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, mill_three_may_take_historic, MILL_TEXT),
        chapter(2, mill_three_may_take_historic, MILL_TEXT),
        chapter(3, mill_three_may_take_historic, MILL_TEXT),
        chapter(4, chapter_four, "IV \u{2014} Historic spells you cast this turn cost {2} less to cast."),
    ],
    lasting_cost_changes: &[LastingCostChange { text: "Historic spells you cast this turn cost {2} less to cast.", change: historic_less, next: None }],
    ..oracle::BALLAD_OF_THE_BLACK_FLAG
};
