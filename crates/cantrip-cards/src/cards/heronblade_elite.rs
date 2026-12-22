use cantrip_api::*;
use cantrip_mechanics::effects::plus_one_counter_on_this;
use cantrip_mechanics::lands;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "{T}: Add X mana of any one color, where X is Heronblade Elite's power." (CR 106.5, 605.1a): his power as the ability resolves, the
/// layers' answer (CR 613); with none or less than none, no mana is added.
fn add_power_mana_of_one_color(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    let power = g.chars(asker.source).power.unwrap_or(0);
    if let Some(color) = color
        && power > 0
    {
        g.add_mana(asker.controller, color.mana(), power as u32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    labels: &[
        "Vigilance",
    ],
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Human) }>),
            plus_one_counter_on_this,
            "Whenever another Human you control enters, put a +1/+1 counter on this creature.",
        ),
        mana_ability(TAP, add_by(add_power_mana_of_one_color).choose_color(), "{T}: Add X mana of any one color, where X is this creature's power."),
    ],
    ..oracle::HERONBLADE_ELITE
};
