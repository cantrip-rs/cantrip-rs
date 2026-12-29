use cantrip_api::*;
use cantrip_oracle as oracle;

/// "A black or artifact creature" (CR 701.21a): "black" read through the source's words (CR 612.2).
fn black_or_artifact_creature(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    let chars = q.chars(id);
    chars.is(CardType::Creature) && (chars.is(CardType::Artifact) || chars.colors.has(q.words(asker.source).color(Color::Black)))
}

/// "Add an amount of {B} equal to the sacrificed creature's mana value." (CR 605.1a, 106.3, 202.3): the creature as it last
/// was on the battlefield.
fn add_black_for_its_mana_value(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let sacrificed = g.mana_ability_cost_objects(CostPart(1));
    let amount = sacrificed.into_iter().map(|o| g.mana_value(o)).sum::<u32>();
    g.add_mana(asker.controller, Mana::B, amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP.and(sacrifice(1, black_or_artifact_creature)),
        add_by(add_black_for_its_mana_value),
        "{T}, Sacrifice a black or artifact creature: Add an amount of {B} equal to the sacrificed creature's mana value.",
    )],
    ..oracle::SOLDEVI_ADNATE
};
