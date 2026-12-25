use cantrip_api::*;
use cantrip_mechanics::next_creature_counter::{enters_with_x_counters, replace_how_the_spell_enters, spell_enters};
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::{self, CREATURE_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

/// "Any number of target opponents each draw a card. Put an ingredient counter on this enchantment, then put an ingredient counter
/// on it for each card drawn this way." (CR 101.4, 121.1, 122.1): each target still legal draws, in turn order; a draw that was
/// replaced or prevented is no card drawn. With no opponent targeted, one counter goes on.
fn each_opponent_draws_then_add_ingredients(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let legal = targets::legal_players(g, item);
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|player| legal.contains(player)).collect();
    let mut drawn = 0;
    for player in opponents {
        drawn += g.draw_with_receipt(player, 1).len() as i32;
    }
    g.end_sentence();
    g.add_counters(item.object, CounterKind::Ingredient, 1);
    g.end_sentence();
    g.add_counters(item.object, CounterKind::Ingredient, drawn);
    Ok(())
}

/// "That creature enters with X additional +1/+1 counters on it, where X is the number of ingredient counters on this enchantment":
/// X is fixed as this ability resolves (the 2024-07-26 ruling), from the counters the enchantment had as it last existed if it has
/// left the battlefield (CR 608.2h).
fn that_creature_enters_with_x_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.obj(item.object).counters(CounterKind::Ingredient) as u32;
    if let Target::Object(spell) = item.subject {
        replace_how_the_spell_enters(g, item, spell, x);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            each_opponent_draws_then_add_ingredients,
            "When this enchantment enters, any number of target opponents each draw a card. Put an ingredient counter on this enchantment, then put an ingredient counter on it for each card drawn this way.",
        )
        .targets(&[targets::OPPONENT.between(0, TargetSpec::ANY_NUMBER).labelled("Opponents who each draw a card")]),
        triggered(
            CREATURE_SPELL_YOU_CAST,
            that_creature_enters_with_x_counters,
            "Whenever you cast a creature spell, that creature enters with X additional +1/+1 counters on it, where X is the number of ingredient counters on this enchantment.",
        ),
    ],
    granted_replacements: &[granted_replacement(
        ReplacementKind::ZoneChange,
        spell_enters,
        enters_with_x_counters,
        "enters with X additional +1/+1 counters",
    )
    .text("that creature enters with X additional +1/+1 counters on it, where X is the number of ingredient counters on this enchantment.")
    .show_captured_value()],
    ..oracle::COMMUNAL_BREWING
};
