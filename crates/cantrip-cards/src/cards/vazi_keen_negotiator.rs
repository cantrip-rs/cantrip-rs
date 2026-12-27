use cantrip_api::*;
use cantrip_mechanics::{effects, history, spent, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "The number of Treasure tokens you created this turn" looks back: a token counts if it was a Treasure as you created it (CR 701.7a),
/// and it neither has to be on the battlefield nor to be a Treasure still (CR 608.2i). One that became a Treasure later does not count. So
/// each token created under your ownership (CR 111.2) is judged by what the game recorded as it entered, the type a word of this
/// card's text (CR 612.2).
fn treasures_you_created_this_turn(g: &dyn Game, item: &StackItem) -> u32 {
    let treasure = g.words(item.object).subtype(Subtype::Treasure);
    let created: Vec<ObjectId> = g
        .history()
        .select(EventQuery::kind(EventMask::ZONE_CHANGE).to(ZoneKind::Battlefield).reason(ZoneReason::Created).this_turn())
        .filter_map(|record| triggers::created_by(g, item.controller, &record.event))
        .collect();
    g.history().entered().filter(|e| created.contains(&e.permanent) && e.chars(g).has_subtype(treasure)).count() as u32
}

fn target_opponent_creates_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = treasures_you_created_this_turn(g, item);
    tokens::target_player_creates_treasures(g, item, 0, x)
}

/// "Whenever an opponent casts a spell or activates an ability, if mana from a Treasure was spent to cast it or activate it" (CR 603.4,
/// 601.2h, 602.2b): a mana ability is an ability too (CR 605.3). The payment is over before the trigger and nothing changes it
/// afterwards, so the condition asked as it triggers is the one asked as it resolves.
fn an_opponent_spends_mana_from_a_treasure(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (player, paid) = match event {
        Event::SpellCast { spell, player, .. } => (*player, spent::mana_from_a_treasure_spent_to_cast(q, *spell)),
        // A trigger event is asked with the history before it, which ends with what this activation cost.
        Event::AbilityActivated { source, player, .. } => {
            (*player, history::mana_from_spent_activating(q, q.history().all().len(), *source, SourceKind::Treasure) > 0)
        }
        _ => return None,
    };
    if paid && q.state().opponents(me.controller).any(|opponent| opponent == player) { Fired::PLAIN } else { None }
}

fn put_a_counter_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_target(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

/// Haste is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            TAP,
            target_opponent_creates_that_many,
            "{T}: Target opponent creates X Treasure tokens, where X is the number of Treasure tokens you created this turn.",
        )
        .targets(&[targets::OPPONENT]),
        triggered(
            when_asked(EventMask(EventMask::SPELL_CAST.0 | EventMask::ABILITY_ACTIVATED.0), an_opponent_spends_mana_from_a_treasure),
            put_a_counter_then_draw,
            "Whenever an opponent casts a spell or activates an ability, if mana from a Treasure was spent to cast it or activate it, put a +1/+1 counter on target creature, then draw a card.",
        )
        .targets(&[targets::CREATURE]),
    ],
    mana_told_apart: ManaAsked::from(SourceKind::Treasure),
    ..oracle::VAZI_KEEN_NEGOTIATOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
