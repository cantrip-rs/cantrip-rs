use cantrip_api::*;
use cantrip_mechanics::{effects, history};
use cantrip_oracle as oracle;

/// "Draw a card, then discard a card. Put a quest counter on Arcade Gannon." (CR 121.1, 701.9, 122.1)
fn loot_then_quest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::loot(g, item)?;
    g.end_sentence();
    g.add_counters(item.object, CounterKind::Quest, 1);
    Ok(())
}

/// "Once during each of your turns, you may cast an artifact or Human spell from your graveyard with mana value less than or equal to the
/// number of quest counters on Arcade Gannon." (CR 601.3, 601.3e, 604.1): a permission for the card's own costs, on its controller's turn
/// only, once a turn for each object. "Human" is read through the words of this text (CR 612.2).
fn cast_an_artifact_or_human(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    if player != asker.controller || q.state().turn.active != player || history::permission_used_this_turn(q, asker) {
        return None;
    }
    let chars = q.chars(card);
    if !chars.is(CardType::Artifact) && !chars.has_subtype(q.words(asker.source).subtype(Subtype::Human)) {
        return None;
    }
    if q.mana_value(card) as i32 > q.obj(asker.source).counters(CounterKind::Quest) {
        return None;
    }
    let def = q.card(chars.card);
    def.has_cost.then(|| Cost::mana(def.cost))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, loot_then_quest, "{T}: Draw a card, then discard a card. Put a quest counter on Arcade Gannon.")],
    granted_ways: &[GrantedWay {
        text: "For Auld Lang Syne \u{2014} Once during each of your turns, you may cast an artifact or Human spell from your graveyard with mana value less than or equal to the number of quest counters on Arcade Gannon.",
        cost: cast_an_artifact_or_human,
        permission: true,
        ..GrantedWay::CAST
    }],
    ..oracle::ARCADE_GANNON
};
