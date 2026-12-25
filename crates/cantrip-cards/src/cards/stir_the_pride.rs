use cantrip_api::*;
use cantrip_mechanics::{effects, entwine, triggers};
use cantrip_oracle as oracle;

/// "Until end of turn, creatures you control gain 'Whenever this creature deals damage, you gain that much life.'" (CR 611.2c,
/// 613.1f): each creature you control as the spell resolves gets the card's own delayed ability in layer 6. The gain is the
/// damage that creature dealt, frozen by `.damage_amount()`, and `.sums_per_subject()` adds up the damage it deals at once.
fn grant_lifegain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let this = g.card_id(&CARD);
    instruction(g, |g| {
        for creature in creatures {
            g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(this, 0)), Duration::EndOfTurn);
        }
    });
    Ok(())
}

/// Each mode is chosen on its own (CR 700.2). Neither has a target. Entwined, the pump comes first (CR 702.42b).
static MODAL: ModalDef = entwine::modal(&[
    mode(effects::creatures_you_control_get::<2, 2>, "Creatures you control get +2/+2 until end of turn."),
    mode(
        grant_lifegain,
        "Until end of turn, creatures you control gain \"Whenever this creature deals damage, you gain that much life.\"",
    ),
]);

/// "Entwine {1}{W}" (CR 702.42a), on top of {4}{W}.
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{1}{W}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {1}{W} (choose both)"],
    delayed: &[triggered(
        when(EventMask::DAMAGE, triggers::this_deals_damage),
        effects::gain_matched_damage_life,
        "Whenever this creature deals damage, you gain that much life.",
    )
    .damage_amount()
    .sums_per_subject()],
    ..oracle::STIR_THE_PRIDE
};
