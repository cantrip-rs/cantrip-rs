use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::job_select::JOB_SELECT;
use cantrip_mechanics::statics::{also_a, has_delayed_ability, have_lifelink, plus_pt};
use cantrip_mechanics::tokens::HERO_1_1_COLORLESS;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "Other commanders you control" (CR 903.3d): the permanents that are designated commanders, under the control of the
/// controller of the creature that has the ability (CR 113.8), other than that creature.
fn other_commanders_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().obj(affected).commander && statics::other_permanents_you_control(q, source, affected, so_far)
}

/// "Has lifelink and \"Other commanders you control get +2/+2 and have lifelink\"" (CR 613.1f): the quoted ability is the
/// creature's own, its two parts given as the creature's two abilities, whether or not it is itself a commander (the
/// 2025-06-06 ruling).
fn have_lifelink_and_the_commander_bonus(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    have_lifelink(view, source, chars);
    has_delayed_ability::<0>(view, source, chars);
    has_delayed_ability::<1>(view, source, chars);
}

const GRANTED: &str = "Other commanders you control get +2/+2 and have lifelink.";
const TEXT: &str = "Equipped creature gets +2/+2, has lifelink and \"Other commanders you control get +2/+2 and have lifelink,\" and is a Performer in addition to its other types.";

pub static CARD: CardDef = CardDef {
    abilities: &[JOB_SELECT, equip(mana("{3}"), "Krishna \u{2014} Equip {3}")],
    delayed: &[
        granted_static_ability(Layer::PtModify, other_commanders_you_control, plus_pt::<2, 2>, GRANTED),
        granted_static_ability(Layer::Ability, other_commanders_you_control, have_lifelink, GRANTED),
    ],
    statics: &[
        static_ability(Layer::Type, attached_object, also_a::<{ lands::sub(Subtype::Performer) }>, TEXT),
        static_ability(Layer::Ability, attached_object, have_lifelink_and_the_commander_bonus, TEXT).continues(),
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 2>, TEXT).continues(),
    ],
    ..oracle::DANCERS_CHAKRAMS
};

pub static EXTRA: &[&CardDef] = &[&HERO_1_1_COLORLESS];
