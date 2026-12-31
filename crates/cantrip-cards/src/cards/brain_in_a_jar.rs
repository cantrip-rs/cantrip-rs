use cantrip_api::*;
use cantrip_mechanics::{choose, effects};
use cantrip_oracle as oracle;

/// "Put a charge counter on this artifact, then you may cast an instant or sorcery spell with mana value equal to the number of charge
/// counters on this artifact from your hand without paying its mana cost." (CR 122.1, 118.9, 608.2g): the counter is put first and
/// counted when the spell is chosen (Scryfall ruling, 2016-04-08), so the mana value asked for is the counters after it - or, if this artifact has left, those it last had (CR 608.2h). The spell is
/// cast for nothing, its X 0 (CR 107.3b), and a card of mana value 0 is never asked for, the counters being at least one (CR 202.3).
fn add_charge_counter_then_may_cast_a_matching_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counters_on_self::<{ CounterKind::Charge as usize }, 1>(g, item)?;
    g.end_sentence();
    let counters = g.obj(item.object).counters(CounterKind::Charge) as u32;
    let you = item.controller;
    choose::may_cast_from_hand_free(g, you, item.object, "instant or sorcery", move |g, card, way| {
        let spell = g.chars_as_cast(card, way.way, you);
        (spell.is(CardType::Instant) || spell.is(CardType::Sorcery)) && way.mana_value == counters
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}, {T}"),
            add_charge_counter_then_may_cast_a_matching_spell,
            "{1}, {T}: Put a charge counter on this artifact, then you may cast an instant or sorcery spell with mana value equal to the number of charge counters on this artifact from your hand without paying its mana cost.",
        ),
        // "Scry X." (CR 701.22a): X is the charge counters removed as the cost was paid (CR 118.3, 107.3a), the ability's X.
        ability(
            cost("{3}, {T}").and(remove_any_number_of_counters(CounterKind::Charge)),
            |g, item| effects::scry(g, item, item.x as usize),
            "{3}, {T}, Remove X charge counters from this artifact: Scry X.",
        ),
    ],
    ..oracle::BRAIN_IN_A_JAR
};
