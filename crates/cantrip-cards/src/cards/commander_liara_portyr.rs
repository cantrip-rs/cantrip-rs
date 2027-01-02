use cantrip_api::*;
use cantrip_mechanics::{combat, library, triggers, zone_cast_from};
use cantrip_oracle as oracle;

/// "Spells you cast from exile this turn cost {X} less to cast, where X is the number of players being attacked. Exile the top X
/// cards of your library. Until end of turn, you may cast spells from among those exiled cards" (CR 608.2h, 611.2c, 406, 601.3): X
/// is counted once, as the ability resolves, and is the same in both sentences.
fn cheaper_from_exile_then_exile_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let x = combat::players_being_attacked(g);
    if x == 0 {
        return Ok(());
    }
    g.spells_cost_this_turn_by(item, you, 0, x);
    g.end_sentence();
    library::exile_top_may_play(g, you, x as usize, you, PlayGrant { expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
    Ok(())
}

/// A spell cast from exile, by any permission (the ruling): the generic part only (CR 118.7a).
fn spells_from_exile_less(q: &dyn Query, _: ObjectId, _: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Spell(spell) if zone_cast_from(q, spell) == Some(ZoneKind::Exile) => CostDelta::less(q.replacement_value()),
        _ => CostDelta::NONE,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_ATTACK,
        cheaper_from_exile_then_exile_x,
        "Whenever you attack, spells you cast from exile this turn cost {X} less to cast, where X is the number of players being attacked. Exile the top X cards of your library. Until end of turn, you may cast spells from among those exiled cards.",
    )],
    lasting_cost_changes: &[LastingCostChange { text: "Spells you cast from exile this turn cost {X} less to cast.", change: spells_from_exile_less, next: None }],
    ..oracle::COMMANDER_LIARA_PORTYR
};
