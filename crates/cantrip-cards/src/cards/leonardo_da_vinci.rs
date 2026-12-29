use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, copy, effects, madness};
use cantrip_oracle as oracle;

fn thopters_have_base_power_and_toughness_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = cards_in_hand(g, item.controller) as i32;
    let thopter = g.words(item.object).subtype(Subtype::Thopter);
    let thopters: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).has_subtype(thopter)).collect();
    instruction(g, |g| {
        for &id in &thopters {
            g.add_effect(item.object, id, EffectKind::SetPt(x, x), Duration::EndOfTurn);
        }
    });
    Ok(())
}

fn loot_and_copy_an_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(&discarded) = effects::loot_discarding(g, item.controller, item.object)?.first() else { return Ok(()) };
    let card = madness::discarded_card_now(g, discarded);
    if !g.obj(card).zone.is(ZoneKind::Graveyard) || !g.chars(card).is(CardType::Artifact) {
        return Ok(());
    }
    let values = g
        .copiable_values(card)
        .sized(0, 2)
        .with_subtype(g.words(item.object).subtype(Subtype::Thopter))
        .with_type(CardType::Artifact)
        .with_type(CardType::Creature)
        .with_keyword(Keyword::Flying);
    copy::exile_and_create_token_copy(g, item, card, values)
}

/// The first ability changes the Thopters its controller controls as it resolves, and X is counted then (CR 611.2c, 608.2h). The second
/// exiles the discarded card from the graveyard if it was an artifact card there, and only then makes a copy of it that is 0/2, a
/// flyer, and a Thopter, an artifact and a creature besides its other types (CR 707.9a-b, 118.12).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{3}{U}{U}"),
            thopters_have_base_power_and_toughness_x,
            "{3}{U}{U}: Until end of turn, Thopters you control have base power and toughness X/X, where X is the number of cards in your hand.",
        ),
        ability(
            cost("{2}{U}, {T}"),
            loot_and_copy_an_artifact,
            "{2}{U}, {T}: Draw a card, then discard a card. If the discarded card was an artifact card, exile it from your graveyard. If you do, create a token that's a copy of it, except it's a 0/2 Thopter artifact creature with flying in addition to its other types.",
        ),
    ],
    ..oracle::LEONARDO_DA_VINCI
};
