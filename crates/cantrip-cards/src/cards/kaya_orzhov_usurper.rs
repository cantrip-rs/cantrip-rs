use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Exile up to two target cards from a single graveyard. You gain 2 life if at least one creature card was exiled this way" (CR
/// 608.2c): the targets still legal are exiled together, and only cards that arrived in exile count.
fn exile_and_gain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = g.exile_all(&targets::legal_objects(g, item));
    if exiled.iter().any(|&card| g.obj(card).zone.is(ZoneKind::Exile) && g.chars(card).is(CardType::Creature)) {
        g.end_sentence();
        g.gain_life(item.controller, 2);
    }
    Ok(())
}

/// "Kaya deals damage to target player equal to the number of cards that player owns in exile and you gain that much life" (CR 608.2h):
/// the cards are counted once, and that many is the life gained, whatever became of the damage (the ruling).
fn damage_for_their_exile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let cards = g.state().zone(Zone::exile(player)).len() as u32;
    g.damage_together(&[(item.object, Target::Player(player), cards)]);
    g.gain_life(item.controller, cards as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            exile_and_gain,
            "+1: Exile up to two target cards from a single graveyard. You gain 2 life if at least one creature card was exiled this way.",
        )
        .targets(targets::UP_TO_TWO_CARDS_FROM_A_SINGLE_GRAVEYARD),
        ability(loyalty(-1), effects::exile_first_target, "\u{2212}1: Exile target nonland permanent with mana value 1 or less.")
            .targets(&[target(targets::nonland_permanent_with_mana_value_at_most::<1>)]),
        ability(
            loyalty(-5),
            damage_for_their_exile,
            "\u{2212}5: Kaya deals damage to target player equal to the number of cards that player owns in exile and you gain that much life.",
        )
        .targets(&[targets::PLAYER]),
    ],
    ..oracle::KAYA_ORZHOV_USURPER
};
