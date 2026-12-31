use cantrip_api::*;
use cantrip_mechanics::{top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Exile the top card of each of those opponents' libraries. You may play those cards this turn, and you may spend mana as
/// though it were mana of any color to cast those spells." (CR 406.3, 305.1, 609.4b): only the opponents whose damage
/// triggered this, their top cards exiled together, and each that arrived in exile playable until the turn ends.
fn exile_the_tops_of_those_opponents(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let tops: Vec<ObjectId> = triggers::opponents_your_pirates_damaged(g, item)
        .into_iter()
        .flat_map(|p| top_of_library(g, p, 1))
        .collect();
    let exiled = g.exile_all(&tops);
    g.end_sentence();
    for card in exiled {
        if g.obj(card).zone.is(ZoneKind::Exile) {
            g.allow_play(card, item.controller, PlayGrant { lands: true, any_color: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::pirates_you_control_deal_damage_to_opponents),
        exile_the_tops_of_those_opponents,
        "Whenever one or more Pirates you control deal damage to your opponents, exile the top card of each of those opponents' libraries. You may play those cards this turn, and you may spend mana as though it were mana of any color to cast those spells.",
    )
    .sums_per_subject()],
    ..oracle::BREECHES_BRAZEN_PLUNDERER
};
