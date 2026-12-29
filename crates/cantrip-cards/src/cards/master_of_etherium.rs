use cantrip_api::*;
use cantrip_mechanics::statics::{self, plus_pt};
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "Master of Etherium's power and toughness are each equal to the number of artifacts you control." (CR 604.3, 613.4a): in
/// every zone, the Master itself counted while it is an artifact of yours.
fn power_and_toughness_are_artifacts_you_control(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let artifacts = lands::count_you_control(q, source, &|c| c.is(CardType::Artifact));
    chars.power = Some(artifacts);
    chars.toughness = Some(artifacts);
}

pub static CARD: CardDef = CardDef {
    statics: &[
        characteristic_defining(
            Layer::PtDefine,
            power_and_toughness_are_artifacts_you_control,
            "Master of Etherium's power and toughness are each equal to the number of artifacts you control.",
        )
        .lost_pt(0, 0),
        // "Other artifact creatures you control get +1/+1." (CR 613.4c)
        static_ability(Layer::PtModify, statics::other_artifact_creatures_you_control, plus_pt::<1, 1>, "Other artifact creatures you control get +1/+1."),
    ],
    ..oracle::MASTER_OF_ETHERIUM
};
