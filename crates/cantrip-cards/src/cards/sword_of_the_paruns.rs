use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::{choose, statics};
use cantrip_oracle as oracle;

/// "As long as equipped creature is [tapped / untapped], [tapped / untapped] creatures you control get ..." (CR 604.1, 613.4c):
/// while the creature this is attached to is `TAPPED` (or not), each creature the Equipment's controller has that is so too,
/// the equipped one among them. Asked again whenever characteristics are computed; an unattached Sword affects nothing.
fn creatures_in_the_state_of_the_equipped_one<const TAPPED: bool>(
    view: &dyn LayerQuery,
    source: ObjectId,
    affected: ObjectId,
    so_far: &Chars,
) -> bool {
    let Some(equipped) = view.state().obj(source).attached_to else { return false };
    // A creature that has left the battlefield is nobody's equipped creature, though the Sword is unattached only as
    // state-based actions are next checked (CR 704.5n).
    view.state().obj(equipped).zone.is(ZoneKind::Battlefield)
        && view.state().obj(equipped).tapped == TAPPED
        && view.state().obj(affected).tapped == TAPPED
        && statics::your_creatures(view, source, affected, so_far)
}

/// "You may tap or untap equipped creature." (CR 701.26, 608.2d): chosen as this resolves; "equipped creature" is the one the
/// Sword is attached to then, or was as it left (CR 608.2h). Nothing for a creature that has left.
fn may_tap_or_untap_equipped_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = g.last_attached_to(item.object).filter(|&c| cantrip_mechanics::targets::permanent(g, c)) else {
        return Ok(());
    };
    let card = g.card_id(&CARD);
    let labels = vec![Label::Card(card, 0), Label::Card(card, 1), Label::Card(card, 2)];
    match choose::one_of(g, item.controller, item.object, labels)? {
        0 => g.tap(creature),
        1 => g.untap(creature),
        _ => {}
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{3}"), may_tap_or_untap_equipped_creature, "{3}: You may tap or untap equipped creature."),
        equip(mana("{3}"), "Equip {3}"),
    ],
    statics: &[
        static_ability(
            Layer::PtModify,
            creatures_in_the_state_of_the_equipped_one::<true>,
            statics::plus_pt::<2, 0>,
            "As long as equipped creature is tapped, tapped creatures you control get +2/+0.",
        ),
        static_ability(
            Layer::PtModify,
            creatures_in_the_state_of_the_equipped_one::<false>,
            statics::plus_pt::<0, 2>,
            "As long as equipped creature is untapped, untapped creatures you control get +0/+2.",
        ),
    ],
    labels: choose::TAP_OR_UNTAP,
    ..oracle::SWORD_OF_THE_PARUNS
};
