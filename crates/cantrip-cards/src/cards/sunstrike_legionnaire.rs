use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::ANOTHER_CREATURE_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature doesn't untap during your untap step."
    keywords: Keywords::of(&[Keyword::DoesNotUntap]),
    abilities: &[
        triggered(ANOTHER_CREATURE_ENTERS, effects::untap_self, "Whenever another creature enters, untap this creature."),
        ability(TAP, effects::tap_targets, "{T}: Tap target creature with mana value 3 or less.")
            .targets(&[target(targets::creature_with_mana_value_at_most::<3>)]),
    ],
    ..oracle::SUNSTRIKE_LEGIONNAIRE
};
