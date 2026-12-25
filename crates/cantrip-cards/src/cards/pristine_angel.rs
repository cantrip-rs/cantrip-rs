use cantrip_api::*;
use cantrip_mechanics::{effects, protection, statics, triggers};
use cantrip_oracle as oracle;

/// "... it has protection from artifacts and from each color" (CR 702.16a, 702.16h): from artifacts whatever their color, and from each
/// of the five colors, so not from a colorless source that is no artifact (CR 105.2c).
fn protection_from_artifacts_and_each_color(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    protection::from_type_apply::<{ CardType::Artifact as u8 }>(q, source, chars);
    protection::from_each_color_apply(q, source, chars);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::itself_while_untapped,
        protection_from_artifacts_and_each_color,
        "As long as this creature is untapped, it has protection from artifacts and from each color.",
    )],
    abilities: &[triggered(triggers::YOU_CAST_A_SPELL, effects::may_untap_self, "Whenever you cast a spell, you may untap this creature.")],
    ..oracle::PRISTINE_ANGEL
};
