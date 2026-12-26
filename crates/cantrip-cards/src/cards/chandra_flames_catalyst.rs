use cantrip_api::*;
use cantrip_mechanics::{effects, lasting_rules, targets};
use cantrip_oracle as oracle;

/// "Target red instant or sorcery card from your graveyard" (CR 115.1): "red" is read through Chandra's words (CR 612.2).
fn red_instant_or_sorcery_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Instant, CardType::Sorcery])
        && matches!(t, Target::Object(id) if q.chars(id).colors.has(q.words(asker.source).color(Color::Red)))
}

/// "−8: Discard your hand, then draw seven cards. Until end of turn, you may cast spells from your hand without paying their mana
/// costs." Any spell cast from the hand this turn, a card drawn later among them (CR 118.9, 611.2c), at the timing it has.
fn new_hand_for_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::discard_hand_then_draw(g, item, 7)?;
    g.give_a_way_this_turn(item, item.controller, 0, false);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::damage_each_opponent_n::<3>, "+1: Chandra deals 3 damage to each opponent."),
        ability(
            loyalty(-2),
            effects::may_cast_first_target_exiling_it_paying_costs,
            "\u{2212}2: You may cast target red instant or sorcery card from your graveyard. If that spell would be put into your graveyard, exile it instead.",
        )
        .targets(&[target(red_instant_or_sorcery_in_your_graveyard)]),
        ability(
            loyalty(-8),
            new_hand_for_free,
            "\u{2212}8: Discard your hand, then draw seven cards. Until end of turn, you may cast spells from your hand without paying their mana costs.",
        ),
    ],
    lasting_ways: &[GrantedWay {
        text: "Until end of turn, you may cast spells from your hand without paying their mana costs.",
        cost: lasting_rules::nothing_for_a_spell,
        from: ZoneKind::Hand,
        ..GrantedWay::CAST
    }],
    ..oracle::CHANDRA_FLAMES_CATALYST
};
