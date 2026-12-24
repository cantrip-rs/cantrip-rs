use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, targets};
use cantrip_oracle as oracle;

/// "Untap this land during each other player's untap step" (CR 502.3): an ability of the land, so losing its abilities later takes it (CR
/// 613.1f, 613.7), and "other" is other than the land's controller.
fn untaps_in_others_untap_steps(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::UntapsInOthersUntapSteps);
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::LAND),
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        untaps_in_others_untap_steps,
        "Enchanted land has \"Untap this land during each other player's untap step.\"",
    )],
    ..oracle::URBAN_BURGEONING
};
