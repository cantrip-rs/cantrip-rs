use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature with power 3 or greater" (CR 115.1, 208.1): its power as the layers make it, as it is chosen and again as the
/// spell resolves (CR 608.2b).
fn creature_with_power_3_or_greater(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    targets::filters::creature(q, asker, id) && q.chars(id).power.is_some_and(|p| p >= 3)
}

/// "Distribute two +1/+1 counters among one or two target creatures." (CR 601.2d): each target gets at least one, so the number of
/// targets announced fixes the shares - both on a lone one, one on each of two. A target illegal as it resolves takes its share
/// with it (CR 608.2b; the ruling).
fn distribute_two_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let share = if item.target_count == 1 { 2 } else { 1 };
    let creatures = targets::legal_objects(g, item);
    effects::counters_on_each(g, &creatures, CounterKind::PlusOne, share);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(effects::exile_first_target, "Exile target creature with power 3 or greater.")
        .targets(&[target(creature_with_power_3_or_greater)]),
    mode(effects::draw_two_cards_and_lose_2_life, "You draw two cards and you lose 2 life."),
    mode(distribute_two_counters, "Distribute two +1/+1 counters among one or two target creatures.")
        .targets(&[targets::CREATURE.between(1, 2)]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::ABZAN_CHARM };
