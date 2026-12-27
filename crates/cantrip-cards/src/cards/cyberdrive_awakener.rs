use cantrip_api::*;
use cantrip_mechanics::statics::{have_flying, other_artifact_creatures_you_control};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{Animation, animate};
use cantrip_oracle as oracle;

/// "Each noncreature artifact you control becomes a 4/4 artifact creature until end of turn." The artifacts are those there as
/// the ability resolves (CR 611.2c), all animated by the one instruction. Each keeps what it is (CR 205.1b: the text names no color
/// or creature type) and gains Creature (layer 4), its base power and toughness set to 4/4 (7b), so counters and pumps count on top.
fn animate_your_noncreature_artifacts(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let artifacts: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Artifact) && !chars.is(CardType::Creature)
        })
        .collect();
    let animation = Animation {
        power: 4,
        toughness: 4,
        colors: None,
        types: TypeSet::of(&[CardType::Artifact]),
        subtypes: &[],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::NONE,
        ability: None,
    };
    g.one_instruction(&mut |g| {
        for &artifact in &artifacts {
            animate(g, item.object, artifact, &animation, Duration::EndOfTurn);
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, other_artifact_creatures_you_control, have_flying, "Other artifact creatures you control have flying.")],
    abilities: &[triggered(
        THIS_ENTERS,
        animate_your_noncreature_artifacts,
        "When this creature enters, each noncreature artifact you control becomes a 4/4 artifact creature until end of turn.",
    )],
    ..oracle::CYBERDRIVE_AWAKENER
};
