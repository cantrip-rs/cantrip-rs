use cantrip_api::*;
use cantrip_mechanics::{lands, triggers};
use cantrip_oracle as oracle;

const PIRATE: u16 = lands::sub(Subtype::Pirate);

/// "Exile the top card of each of those opponents' libraries. You may play those cards this turn, and you may spend mana as though it
/// were mana of any color to cast those spells." (CR 401.2, 601.3, 609.4b): one card for each opponent the Pirates damaged, all exiled
/// together. A land among them is played under the usual rules (CR 305.1).
fn exile_the_top_card_of_each_of_those_opponents(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents = triggers::opponents_dealt_that_damage::<PIRATE>(g, item);
    let tops: Vec<ObjectId> = opponents.into_iter().filter_map(|p| g.state().zone(Zone::library(p)).first().copied()).collect();
    let exiled = g.exile_all(&tops);
    g.end_sentence();
    let grant = PlayGrant { lands: true, expiry: Expiry::EndOfTurn, any_color: true, ..PlayGrant::CAST };
    for card in exiled {
        if g.obj(card).zone.is(ZoneKind::Exile) {
            g.allow_play(card, item.controller, grant);
        }
    }
    Ok(())
}

/// "Partner (You can have two commanders if both have partner.)" (CR 702.124) only lets a deck have two commanders: it does nothing in
/// play, so it has no ability here.
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Menace]),
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::subtype_you_control_deal_damage_to_opponents::<PIRATE>),
        exile_the_top_card_of_each_of_those_opponents,
        "Whenever one or more Pirates you control deal damage to your opponents, exile the top card of each of those opponents' libraries. You may play those cards this turn, and you may spend mana as though it were mana of any color to cast those spells.",
    )
    .sums_per_subject()],
    ..oracle::BREECHES_BRAZEN_PLUNDERER
};
