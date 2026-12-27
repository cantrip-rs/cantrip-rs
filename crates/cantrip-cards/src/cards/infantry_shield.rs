use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{has_delayed_ability, have_menace};
use cantrip_mechanics::{mobilize, targets};
use cantrip_oracle as oracle;

/// "Mobilize X, where X is its power." (CR 702.181a, 107.3, 608.2h): the creature's power as the ability resolves, or as it
/// last was on the battlefield (CR 113.7a); none for a power of 0 or less (CR 107.1b).
fn mobilize_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = targets::power_or_last_known(g, item.object).max(0) as usize;
    mobilize::mobilize(g, item, x)
}

/// "Equipped creature has menace and mobilize X" (CR 613.1f): one effect in layer 6. Mobilize's sacrifice is the first
/// delayed ability (`mobilize`), so the ability the creature gains is the second.
fn have_menace_and_mobilize(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    have_menace(view, source, chars);
    has_delayed_ability::<1>(view, source, chars);
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    delayed: &[
        mobilize::SACRIFICE,
        mobilize::trigger_x(
            mobilize_its_power,
            "Mobilize X, where X is its power. (Whenever it attacks, create X tapped and attacking 1/1 red Warrior creature tokens. Sacrifice them at the beginning of the next end step.)",
        ),
    ],
    statics: &[static_ability(Layer::Ability, attached_object, have_menace_and_mobilize, "Equipped creature has menace and mobilize X, where X is its power.")],
    ..oracle::INFANTRY_SHIELD
};

pub static EXTRA: &[&CardDef] = &[&mobilize::WARRIOR];
