use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Cards in graveyards can't be the targets of spells or abilities" (CR 115.1, 601.2c, 608.2b): any card in any graveyard, whoever
/// controls the spell or ability. What affects a card there without targeting it still does (the card's ruling).
fn cards_in_graveyards(q: &dyn LayerQuery, _: ObjectId, subject: ObjectId) -> bool {
    q.state().obj(subject).zone.kind() == ZoneKind::Graveyard
}

/// "Exile this artifact and all cards from all graveyards. Draw a card." (CR 406.2, 121.1): the Gravestone is exiled only as the
/// ability resolves, together with the cards; one that has left the battlefield by then is not (CR 400.7), and the rest happens.
fn exile_this_and_all_graveyards_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut exiled = vec![item.object];
    for player in g.state().apnap().collect::<Vec<_>>() {
        exiled.extend(g.state().graveyard_cards(player));
    }
    g.exile_all(&exiled);
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    targeting_rules: &[TargetingRule { kind: TargetingRuleKind::Forbid(|_, _, _, _| true), applies: cards_in_graveyards }],
    abilities: &[ability(
        cost("{4}, {T}"),
        exile_this_and_all_graveyards_then_draw,
        "{4}, {T}: Exile this artifact and all cards from all graveyards. Draw a card.",
    )],
    ..oracle::SILENT_GRAVESTONE
};
