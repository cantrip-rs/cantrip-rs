use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Put a lore counter on each Saga you control": all at once (CR 122.6), each Saga's chapter abilities then triggering for its own
/// counter (CR 715.2b).
fn a_lore_counter_on_each_saga(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let saga = g.words(item.object).subtype(Subtype::Saga);
    let puts: Vec<_> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).has_subtype(saga))
        .map(|id| (id, CounterKind::Lore, 1))
        .collect();
    g.add_counters_together(&puts);
    Ok(())
}

/// "Target Saga or enchantment creature you control" (CR 115.1, 205.2b): a Saga, or a permanent that is an enchantment and a creature.
fn saga_or_enchantment_creature_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Saga) }>(q, asker, t)
        || matches!(t, Target::Object(id) if q.is_on_battlefield(id)
            && q.controller(id) == asker.controller
            && q.chars(id).is(CardType::Enchantment)
            && q.chars(id).is(CardType::Creature))
}

fn saga_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Saga])
}

static MODAL: ModalDef = modes(&[
    mode(effects::return_first_target_to_hand, "Return target Saga or enchantment creature you control to its owner's hand.")
        .targets(&[target(saga_or_enchantment_creature_you_control)]),
    mode(effects::return_first_target_to_hand, "Return target Saga card from your graveyard to your hand.")
        .targets(&[target(saga_card_in_your_graveyard)]),
])
.choose(0, 1);

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, a_lore_counter_on_each_saga, "{T}: Put a lore counter on each Saga you control. Activate only as a sorcery.").sorcery_speed(),
        modal_triggered(
            triggers::THIS_DIES,
            &MODAL,
            "When Satsuki dies, choose up to one \u{2014}\n\u{2022} Return target Saga or enchantment creature you control to its owner's hand.\n\u{2022} Return target Saga card from your graveyard to your hand.",
        ),
    ],
    ..oracle::SATSUKI_THE_LIVING_LORE
};
