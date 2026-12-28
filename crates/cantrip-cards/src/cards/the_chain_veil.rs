use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "If you didn't activate a loyalty ability of a planeswalker this turn" (CR 603.4): asked of the turn's activations, each with the
/// types its source had as it began, so the planeswalker may be gone since (the ruling).
fn no_planeswalker_activated(q: &dyn Query, asker: &Asker) -> bool {
    !q.history().select(EventQuery::kind(EventMask::ABILITY_ACTIVATED).player(asker.controller).this_turn()).any(|r| {
        matches!(r.event, Event::AbilityActivated { ability, types, .. }
            if types.has(CardType::Planeswalker) && q.activated_ability(ability).is_some_and(|def| def.is_loyalty_ability()))
    })
}

/// "For each planeswalker you control, you may activate one of its loyalty abilities once this turn as though none of its loyalty
/// abilities have been activated this turn" (CR 606.3): a rule about the player, so planeswalkers that come later have it too, and each
/// resolution adds one (the rulings).
fn one_more_activation_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_player_effect(item.controller, item.object, EffectKind::ExtraLoyaltyActivation, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_END_STEP,
            effects::you_lose_life::<2>,
            "At the beginning of your end step, if you didn't activate a loyalty ability of a planeswalker this turn, you lose 2 life.",
        )
        .condition(no_planeswalker_activated),
        ability(
            cost("{4}").and(TAP),
            one_more_activation_each,
            "{4}, {T}: For each planeswalker you control, you may activate one of its loyalty abilities once this turn as though none of its loyalty abilities have been activated this turn.",
        ),
    ],
    ..oracle::THE_CHAIN_VEIL
};
