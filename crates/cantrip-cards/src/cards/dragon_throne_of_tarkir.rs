use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets};
use cantrip_oracle as oracle;

/// "{2}, {T}: Other creatures you control gain trample and get +X/+X until end of turn, where X is this creature's power." (CR
/// 608.2h, 107.1b): the equipped creature's ability, X its power as it resolves, or as it last was (the ruling), and 0 where that
/// is negative.
fn others_gain_trample_and_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = targets::power_or_last_known(g, item.object).max(0);
    effects::pump_other_creatures_you_control_and_gain(g, item, x, x, &[Keyword::Trample]);
    Ok(())
}

/// "Equipped creature has defender and "..."" (CR 613.1f): one effect in layer 6.
fn defender_and_the_ability(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_defender(view, source, chars);
    statics::grant_delayed_ability(view, source, chars);
}

const TEXT: &str = "Equipped creature has defender and \"{2}, {T}: Other creatures you control gain trample and get +X/+X until end of turn, where X is this creature's power.\"";

pub static CARD: CardDef = CardDef {
    abilities: &[attach::equip(mana("{3}"), "Equip {3}")],
    delayed: &[ability(
        cost("{2}").and(TAP),
        others_gain_trample_and_grow,
        "{2}, {T}: Other creatures you control gain trample and get +X/+X until end of turn, where X is this creature's power.",
    )],
    statics: &[static_ability(Layer::Ability, attach::attached_object, defender_and_the_ability, TEXT)],
    ..oracle::DRAGON_THRONE_OF_TARKIR
};
