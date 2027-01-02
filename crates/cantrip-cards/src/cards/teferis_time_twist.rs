use cantrip_api::*;
use cantrip_mechanics::{delayed, library, targets};
use cantrip_oracle as oracle;

const IF_CREATURE: &[(CounterKind, EnteringIs)] = &[(CounterKind::PlusOne, EnteringIs::Type(CardType::Creature))];

/// "Return that card to the battlefield under its owner's control at the beginning of the next end step. If it enters as a creature,
/// it enters with an additional +1/+1 counter on it." (CR 603.7, 400.7): the card is the delayed ability's subject, if still exiled as
/// the card it was (a token has ceased to exist, CR 111.7). Whether it is a creature is judged as it enters (CR 614.1c, 614.12), so the
/// counter comes from `CountersIf` on that entering check, and is put on it as it enters the battlefield. The cards of a merged
/// permanent return together, each judged on its own (CR 731.3c).
fn return_with_a_counter_if_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = match item.subject {
        Target::Object(card) => vec![card],
        _ => g.event_objects(item).to_vec(),
    };
    let entering: Vec<(ObjectId, PlayerId, bool)> = library::still_exiled(g, &cards).into_iter().map(|card| (card, g.obj(card).owner, false)).collect();
    g.put_all_onto_battlefield_with_counters_if(item, &entering, CountersIf { amount: 1, parts: IF_CREATURE })?;
    Ok(())
}

/// "Exile target permanent you control. Return that card to the battlefield under its owner's control at the beginning of the next end
/// step." (CR 603.7): the exile and the delayed return are the shared `exile_target_then_return_at_next_end_step_0` (Ennis prints it).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT_YOU_CONTROL], delayed::exile_target_then_return_at_next_end_step_0),
    delayed: &[delayed_trigger(return_with_a_counter_if_creature, "Return that card to the battlefield under its owner's control at the beginning of the next end step. If it enters as a creature, it enters with an additional +1/+1 counter on it.")],
    ..oracle::TEFERIS_TIME_TWIST
};
