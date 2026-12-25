use cantrip_api::*;
use cantrip_mechanics::{choose, statics};
use cantrip_oracle as oracle;

/// "As this creature enters, choose odd or even" (CR 614.12a, 607.2d), kept on the permanent as the chosen quality.
fn enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose::option_as_enters(g, entering, &CARD, 0..2)
}

/// "Protection from each mana value of the chosen quality" (CR 702.16a, 202.3): every odd one or every even one, zero with the even.
/// Where no quality was chosen it has none.
fn protection_from_the_chosen_quality(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    if let Some(chosen) = choose::chosen_option_in_layers(q, source, &CARD) {
        chars.protect_from_mana_values(if chosen == 0 { ManaValueSet::ODD } else { ManaValueSet::EVEN });
    }
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters),
    labels: choose::ODD_OR_EVEN,
    statics: &[static_ability(
        Layer::Ability,
        statics::itself,
        protection_from_the_chosen_quality,
        "This creature has protection from each mana value of the chosen quality.",
    )],
    ..oracle::LAVABRINK_VENTURER
};
