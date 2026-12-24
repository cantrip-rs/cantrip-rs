use cantrip_api::*;
use cantrip_mechanics::{casualty, library};
use cantrip_oracle as oracle;

/// "Each opponent exiles the top card of their library. You may cast spells from among those cards this turn. If you cast a
/// spell this way, pay life equal to that spell's mana value rather than pay its mana cost." (CR 101.4, 118.9, 119.4)
/// A land among them is not a spell, so it is not a card the caster may cast. Casualty 2 copies the spell (CR 702.153a, 707.10),
/// and the copy's exiled cards are the copy's own, castable the same way.
fn each_opponent_exiles(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let grant = PlayGrant { expiry: Expiry::EndOfTurn, life_for_mana_value: true, ..PlayGrant::CAST };
    for card in library::each_opponent_exiles_top(g, item.controller, 1) {
        g.allow_play(card, item.controller, grant);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], each_opponent_exiles),
    optional_cost: Some(casualty::optional::<2>()),
    labels: &["Cast without casualty", "Casualty 2: sacrifice a creature with power 2 or greater"],
    abilities: &[casualty::trigger("Casualty 2 (As you cast this spell, you may sacrifice a creature with power 2 or greater. When you do, copy this spell.)")],
    ..oracle::XANDERS_PACT
};
