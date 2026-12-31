use cantrip_api::*;
use cantrip_mechanics::{combat, library, tokens, triggers};
use cantrip_oracle as oracle;

/// "Each player mills a card. If a land card was milled this way, create a Treasure token. Until end of turn, you may cast a spell from
/// among those cards." (CR 701.17a, 601.3): the cards mill together and make one Treasure at most, for a land card a replacement effect
/// sent anywhere (the owner's ruling, 2026-12-29). Any of the cards in a public zone (CR 701.17c) may be cast, for its costs and at its usual time, until one has been (`PlayGrant::among`); a land is not a spell.
fn mug(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let milled = library::each_player_mills(g, 1);
    g.end_sentence();
    if milled.milled.iter().any(|&card| g.chars(card).is(CardType::Land)) {
        tokens::create_a_treasure(g, item)?;
    }
    g.end_sentence();
    let Some(&first) = milled.cards.first() else { return Ok(()) };
    let grant = PlayGrant { expiry: Expiry::EndOfTurn, among: Some(Among::one(first)), ..PlayGrant::CAST };
    for card in milled.cards {
        g.allow_play(card, item.controller, grant);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    block_rules: &[combat::greater_power_cant_block_this],
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        mug,
        "Mug \u{2014} Whenever Locke attacks, each player mills a card. If a land card was milled this way, create a Treasure token. Until end of turn, you may cast a spell from among those cards.",
    )],
    ..oracle::LOCKE_TREASURE_HUNTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
