use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Untap all green and/or blue creatures you control during each other player's untap step" (CR 502.3, 611.3a): a creature its
/// controller controls that is green, blue, or both, judged as it is now, with the color words read through this object's text.
fn green_and_or_blue_creatures_you_control(q: &dyn Query, asker: &Asker, object: ObjectId) -> bool {
    let (colors, words) = (q.chars(object).colors, q.words(asker.source));
    statics::creature_you_control(q, asker, object) && (colors.has(words.color(Color::Green)) || colors.has(words.color(Color::Blue)))
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, statics::other_creatures_of_color_you_control::<{ Color::Green as u8 }>, statics::plus_pt::<1, 1>, "Other green creatures you control get +1/+1."),
        static_ability(Layer::PtModify, statics::other_creatures_of_color_you_control::<{ Color::Blue as u8 }>, statics::plus_pt::<1, 1>, "Other blue creatures you control get +1/+1."),
    ],
    untap_in_others_untap_steps: &[green_and_or_blue_creatures_you_control],
    ..oracle::MURKFIEND_LIEGE
};
