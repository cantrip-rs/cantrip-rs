use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, statics, triggers};
use cantrip_oracle as oracle;

/// "Karn's power and toughness are each equal to the greatest mana value among artifacts you control." (CR 604.3, 613.4a):
/// a characteristic-defining ability, in every zone, Karn's own mana value counting while it is one of those artifacts.
fn greatest_artifact_mana_value(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::power_is_greatest_mana_value_among_type_you_control::<{ CardType::Artifact as u8 }>(q, source, chars);
    chars.toughness = chars.power;
}

/// "At the beginning of your upkeep, add {C} for each artifact you control. This mana can't be spent to cast nonartifact
/// spells. Until end of turn, you don't lose this mana as steps and phases end." (CR 106.4, 106.6, 500.5, 608.2h): a triggered
/// ability that uses the stack, not a mana ability; the artifacts are counted as it resolves (the rulings).
fn add_colorless_for_artifacts(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let artifacts = artifacts_you_control(g, item.controller) as u32;
    g.add_mana_with(item.controller, Mana::C, artifacts, Some(ManaRestriction::NotNonartifactSpells), ManaLasts::Turn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        greatest_artifact_mana_value,
        "Karn's power and toughness are each equal to the greatest mana value among artifacts you control.",
    )
    .lost_pt(0, 0)],
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        add_colorless_for_artifacts,
        "At the beginning of your upkeep, add {C} for each artifact you control. This mana can't be spent to cast nonartifact spells. Until end of turn, you don't lose this mana as steps and phases end.",
    )],
    ..oracle::KARN_LEGACY_REFORGED
};
