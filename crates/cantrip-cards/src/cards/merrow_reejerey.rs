use cantrip_api::*;
use cantrip_mechanics::statics::{other_creatures_of_subtype_you_control, plus_pt};
use cantrip_mechanics::{choose, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a Merfolk spell, you may tap or untap target permanent." The spell is a Merfolk by its characteristics
/// (CR 205.3m, 603.2): a kindred spell of the type counts too, and so does a changeling. The target is chosen as the trigger
/// goes on the stack (CR 603.3d), and as it resolves its controller chooses Tap, Untap or Do nothing (CR 608.2d, 701.26).
fn tap_or_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    choose::may_tap_or_untap_target(g, item, card)
}

/// "Other Merfolk creatures you control get +1/+1." (CR 613.4c, 205.3m): every other permanent that is a creature and a Merfolk
/// under the Reejerey's controller's control, read as the earlier layers left it.
const LORD: &str = "Other Merfolk creatures you control get +1/+1.";

pub static CARD: CardDef = CardDef {
    labels: choose::TAP_OR_UNTAP,
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::subtype_spell_you_cast::<{ lands::sub(Subtype::Merfolk) }>),
        tap_or_untap,
        "Whenever you cast a Merfolk spell, you may tap or untap target permanent.",
    )
    .targets(&[targets::PERMANENT])],
    statics: &[static_ability(
        Layer::PtModify,
        other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Merfolk) }>,
        plus_pt::<1, 1>,
        LORD,
    )],
    ..oracle::MERROW_REEJEREY
};
