use cantrip_api::*;
use cantrip_mechanics::{effects, lands, protection, statics};
use cantrip_oracle as oracle;

/// "Any of this creature's colors" (CR 106.5, 613.1e): the colors the Human has as the ability is activated; a colorless one has
/// none to choose, and the ability adds nothing.
fn its_colors(q: &dyn Query, asker: &Asker) -> ColorSet {
    q.chars(asker.source).colors
}

/// "Protection from Werewolves" (CR 702.16a), "Human creatures you control have "{T}: Add one mana of any of this creature's
/// colors."" (CR 613.1f) and "{4}{G}{W}, {T}: Put a +1/+1 counter on each creature you control." (CR 122.1a).
pub static CARD: CardDef = CardDef {
    delayed: &[mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any of this creature's colors.").colors_from(its_colors)],
    statics: &[
        protection::from_subtype::<{ Subtype::Werewolf as u16 }>("Protection from Werewolves"),
        static_ability(
            Layer::Ability,
            statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Human) }>,
            statics::grant_delayed_ability,
            "Human creatures you control have \"{T}: Add one mana of any of this creature's colors.\"",
        ),
    ],
    abilities: &[ability(cost("{4}{G}{W}, {T}"), effects::plus_one_counter_on_each_creature_you_control, "{4}{G}{W}, {T}: Put a +1/+1 counter on each creature you control.")],
    ..oracle::KATILDA_DAWNHART_PRIME
};
