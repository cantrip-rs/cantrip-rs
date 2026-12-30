use cantrip_api::*;
use cantrip_mechanics::{delayed, prevention, targets};
use cantrip_oracle as oracle;

/// "a white card": a card that is white, read through this card's own colour words (CR 612.2).
fn white_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::White))
}

/// "Prevent the next 7 damage that would be dealt to any target this turn. If it's a creature, put a +0/+1 counter on it for each 1
/// damage prevented this way at the beginning of the next end step." (CR 615.7, 603.7): a shield of 7 until the turn ends, then a
/// delayed ability about the target if it is a creature as this resolves (CR 608.2c), whether or not the shield ever prevents
/// anything.
fn shield_then_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::next_damage_to_target(g, item, 0, 0, 7);
    g.end_sentence();
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    if g.chars(target).is(CardType::Creature) {
        delayed::at_next_end_step(g, item, 0, Target::Object(target));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[way(exile_from_hand(1, white_card), ZoneKind::Hand, "Exile a white card from your hand")],
    spell: spell(&[targets::ANY], shield_then_counters),
    delayed: &[delayed_trigger(
        prevention::plus_zero_plus_one_counter_on_subject_for_each_1_prevented,
        "If it's a creature, put a +0/+1 counter on it for each 1 damage prevented this way at the beginning of the next end step.",
    )],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next 7 damage that would be dealt to any target this turn.")],
    ..oracle::SCARS_OF_THE_VETERAN
};
