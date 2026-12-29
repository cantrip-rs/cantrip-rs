use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control, targets};
use cantrip_oracle as oracle;

/// "Up to X target creatures you control get +1/+0 and gain indestructible until end of turn, where X is the number of
/// Bobbleheads you control as you activate this ability." (CR 601.2c, 602.2b): the targets that X allows are chosen as it is
/// activated and nothing counts again (the ruling).
fn pump_and_protect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::targets_get_and_gain(g, item, 1, 0, Keyword::Indestructible)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        ability(
            cost("{3}, {T}"),
            pump_and_protect,
            "{3}, {T}: Up to X target creatures you control get +1/+0 and gain indestructible until end of turn, where X is the number of Bobbleheads you control as you activate this ability. Activate only as a sorcery.",
        )
        .sorcery_speed()
        .targets(&[targets::CREATURE_YOU_CONTROL.between(0, TargetSpec::COUNTED)])
        .counted_by(|q, asker| permanents_with_subtype_you_control(q, asker.controller, q.words(asker.source).subtype(Subtype::Bobblehead)) as u32),
    ],
    ..oracle::ENDURANCE_BOBBLEHEAD
};
