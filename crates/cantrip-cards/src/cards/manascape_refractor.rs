use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_mechanics::statics::{grant_activated_abilities_of_permanents, itself};
use cantrip_oracle as oracle;

/// "This artifact has all activated abilities of all lands on the battlefield" (CR 604.1, 613.1f): whoever controls the land, its mana
/// abilities among them. Each is this artifact's own as written, so "this land" in it means this artifact.
fn activated_abilities_of_all_lands(view: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    grant_activated_abilities_of_permanents(view, chars, |_| true, |donor| donor.is(CardType::Land));
}

/// "You may spend mana as though it were mana of any color to pay the activation costs of this artifact's abilities" (CR 609.4b): every
/// ability it has, however it has it, for its controller alone. {C} in a cost is no color, so it still takes colorless mana.
fn this_artifacts_abilities(_: &dyn Query, asker: &Asker, spending: &SpendingAsked) -> AnyMana {
    match spending.purpose {
        SpendingFor::Activating(..) if spending.player == asker.controller && spending.source == Some(asker.source) => AnyMana::Color,
        _ => AnyMana::No,
    }
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    statics: &[static_ability(
        Layer::Ability,
        itself,
        activated_abilities_of_all_lands,
        "This artifact has all activated abilities of all lands on the battlefield.",
    )],
    spend_any_mana: &[this_artifacts_abilities],
    ..oracle::MANASCAPE_REFRACTOR
};
