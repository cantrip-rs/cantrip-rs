use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics::plus_pt, targets};
use cantrip_oracle as oracle;

/// "Another target Aura or Equipment card from your graveyard" (CR 115.1, 400.7): a card there is the subtypes it has in a
/// graveyard, so an Aura or Equipment card of any card type qualifies, and this card (exiled as the cost) never does.
fn another_aura_or_equipment_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::another_card_in_your_graveyard(q, asker, t, &[])
        && matches!(t, Target::Object(id) if q.chars(id).has_subtype(Subtype::Aura) || q.chars(id).has_subtype(Subtype::Equipment))
}

const TARGET: TargetSpec = target(another_aura_or_equipment_card_in_your_graveyard);

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        attach::attached_object,
        plus_pt::<2, 2>,
        "Enchanted creature gets +2/+2.",
    )],
    enchant: Some(targets::CREATURE),
    abilities: &[ability(
        cost("{1}{W}").and(EXILE_THIS),
        effects::return_first_target_to_hand,
        "{1}{W}, Exile this card from your graveyard: Return another target Aura or Equipment card from your graveyard to your hand.",
    )
    .targets(&[TARGET])
    .from(ZoneKind::Graveyard)],
    ..oracle::SPECTRAL_STEEL
};
