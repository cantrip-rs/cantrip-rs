use cantrip_api::*;
use cantrip_mechanics::{effects, hand, targets};
use cantrip_oracle as oracle;

/// "{T}: Draw a card, then discard a card. If you discarded an instant or sorcery card this way, each opponent loses 1 life
/// and you gain 1 life." (CR 121.1, 701.9, 119.3). What a card discarded was is read where it went (`hand::discarded_chars`).
fn loot_and_drain_on_instant_or_sorcery(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let discarded = effects::loot_discarding(g, item.controller, item.object)?;
    let instant_or_sorcery = discarded
        .iter()
        .any(|&card| hand::discarded_chars(&*g, card).is_some_and(|chars| chars.is(CardType::Instant) || chars.is(CardType::Sorcery)));
    if instant_or_sorcery {
        effects::each_opponent_loses_1_life_you_gain_1(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, loot_and_drain_on_instant_or_sorcery, "{T}: Draw a card, then discard a card. If you discarded an instant or sorcery card this way, each opponent loses 1 life and you gain 1 life."),
        ability(cost("{2}").and(SACRIFICE_THIS), effects::may_cast_first_target_this_turn_then_exile, "{2}, Sacrifice Vohar: You may cast target instant or sorcery card from your graveyard this turn. If that spell would be put into your graveyard, exile it instead. Activate only as a sorcery.")
            .targets(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD])
            .sorcery_speed(),
    ],
    ..oracle::VOHAR_VODALIAN_DESECRATOR
};
