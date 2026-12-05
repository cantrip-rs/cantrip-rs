use cantrip_api::*;
use cantrip_mechanics::triggers::you_attack_with_a_creature_of_subtype;
use cantrip_mechanics::{cost_reduction, effects, hand, lands, select};
use cantrip_oracle as oracle;

/// "Draw that many cards, then you may put a permanent card from your hand onto the battlefield." (CR 121.2, 608.2c, 110.4a):
/// "that many" is the number of Dragons that attacked together, the trigger's subjects as it triggered - one that has left
/// the battlefield since still counts (the 2017-08-25 ruling). Then one permanent card at most, however many Dragons attacked;
/// the question is asked with the whole hand shown, the cards just drawn in it.
fn draw_then_put_a_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let many = g.event_objects(item).len() as u32;
    effects::draw(g, item, many)?;
    g.end_sentence();
    let permanent = select::Selection::of(select::up_to(1), &[select::PERMANENT_CARD]).called("permanent");
    hand::may_put_up_to_onto_battlefield(g, item.controller, item.object, permanent)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "Eminence - As long as The Ur-Dragon is in the command zone or on the battlefield, other Dragon spells you cast cost {1}
    // less to cast." (CR 113.6b, 601.2f): the core never asks a source about its own cast ("other"), and "you" in the command
    // zone is its owner (CR 108.4a).
    cost_changes: &[cost_reduction::subtype_spells_you_cast::<1, { lands::sub(Subtype::Dragon) }>],
    cost_changes_function_in: ZoneKinds::of(&[ZoneKind::Command, ZoneKind::Battlefield]),
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Dragon) }>),
        draw_then_put_a_permanent,
        "Whenever one or more Dragons you control attack, draw that many cards, then you may put a permanent card from your hand onto the battlefield.",
    )
    .once_per_batch()],
    ..oracle::THE_UR_DRAGON
};
