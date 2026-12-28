use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "Get +1/+0 for each artifact token you control" (CR 613.4c, layer 7c): "you" is Thorin's controller, and the tokens are counted as
/// the layers make them, so an artifact that is no token and a token that is no artifact don't count.
fn plus_one_power_per_artifact_token_you_control(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = view.state();
    let you = state.obj(source).controller;
    let n = state
        .battlefield()
        .iter()
        .filter(|&&id| state.obj(id).controller == you && state.obj(id).token && view.chars(id).is(CardType::Artifact))
        .count() as i32;
    chars.power = chars.power.map(|v| v + n);
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Dwarf) }>),
        tokens::create_a_treasure,
        "Whenever Thorin or another Dwarf you control enters, create a Treasure token.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Dwarf) }>,
        plus_one_power_per_artifact_token_you_control,
        "Other Dwarves you control get +1/+0 for each artifact token you control.",
    )],
    ..oracle::THORIN_KING_OF_DURINS_FOLK
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
