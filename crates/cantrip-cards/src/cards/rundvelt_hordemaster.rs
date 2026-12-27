use cantrip_api::*;
use cantrip_mechanics::{lands, statics, triggers};
use cantrip_oracle as oracle;

/// "Exile the top card of your library. If it's a Goblin creature card, you may cast that card until the end of your next turn"
/// (CR 406, 601.3, 514.2): the card is judged as it lies in exile, "Goblin" read through this card's words (CR 612.2), and
/// offered only to be cast. An empty library exiles nothing.
fn exile_top_and_maybe_allow_a_goblin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(&top) = g.state().zone(Zone::library(item.controller)).first() else { return Ok(()) };
    let exiled = g.exile(top);
    let goblin = g.words(item.object).subtype(Subtype::Goblin);
    let chars = g.chars(exiled);
    if g.obj(exiled).zone.is(ZoneKind::Exile) && chars.is(CardType::Creature) && chars.has_subtype(goblin) {
        g.allow_play(exiled, item.controller, PlayGrant { instead: None, lands: false, expiry: Expiry::EndOfYourNextTurn, ..PlayGrant::CAST });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Goblin) }>,
        statics::plus_pt::<1, 1>,
        "Other Goblins you control get +1/+1.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_subtype_you_control_dies::<{ lands::sub(Subtype::Goblin) }>),
        exile_top_and_maybe_allow_a_goblin,
        "Whenever this creature or another Goblin you control dies, exile the top card of your library. If it's a Goblin creature card, you may cast that card until the end of your next turn.",
    )],
    ..oracle::RUNDVELT_HORDEMASTER
};
