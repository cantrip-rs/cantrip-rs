use cantrip_api::*;
use cantrip_mechanics::attach::{attach_to_target, attached_object, equip};
use cantrip_mechanics::statics::have_menace;
use cantrip_mechanics::{party, targets, triggers};
use cantrip_oracle as oracle;

/// "Equipped creature gets +1/+0 for each creature in your party" (CR 613.4c, 700.8): the party counts the creatures the Equipment's
/// controller controls as the earlier layers leave them (CR 613.1), with the Equipment's controller as "your".
fn plus_power_per_creature_in_your_party(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let controller = view.controller(source);
    let n = party::size_in_layers(view, controller) as i32;
    chars.power = chars.power.map(|v| v + n);
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // CR 701.3b: it is attached only if the target is still a legal one as this resolves; nothing is otherwise.
        triggered(triggers::THIS_ENTERS, attach_to_target, "When this Equipment enters, attach it to target creature you control.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
        equip(mana("{2}{B}{R}"), "Equip {2}{B}{R}"),
    ],
    statics: &[
        static_ability(
            Layer::PtModify,
            attached_object,
            plus_power_per_creature_in_your_party,
            "Equipped creature gets +1/+0 for each creature in your party.",
        ),
        static_ability(Layer::Ability, attached_object, have_menace, "Equipped creature has menace."),
    ],
    ..oracle::RAVAGERS_MACE
};
