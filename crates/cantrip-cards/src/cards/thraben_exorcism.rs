use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Target Spirit, creature with disturb, or enchantment" (CR 109.2, 115.1): each is a permanent on the battlefield, no card in
/// a graveyard. A creature has disturb (CR 702.146a) while the keyword is in the text it has now, that of any card of a merged permanent
/// included (CR 702.140e), so one showing its back face, or one that lost its abilities (CR 613.1f), does not.
fn spirit_creature_with_disturb_or_enchantment(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_of_subtype::<{ lands::sub(Subtype::Spirit) }>(q, asker, t)
        || (targets::ENCHANTMENT.filter)(q, asker, t)
        || targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if has_disturb(q, id))
}

fn has_disturb(q: &dyn Query, creature: ObjectId) -> bool {
    let mut texts = q.card_table().texts(q.state(), q.obj(creature));
    texts.any(|text| q.card(text).ways.iter().any(|way| way.kind == WayKind::Disturb)) && !q.lost_all_abilities(creature)
}

/// "Exile target Spirit, creature with disturb, or enchantment."
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(spirit_creature_with_disturb_or_enchantment)], effects::exile_first_target),
    ..oracle::THRABEN_EXORCISM
};
