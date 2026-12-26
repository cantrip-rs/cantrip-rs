use cantrip_api::*;
use cantrip_mechanics::{choose, cost_reduction, effects, haste_until_end_of_turn, select, statics, tokens};
use cantrip_oracle as oracle;

/// "+1: Scry 1. You may tap an untapped artifact you control. If you do, draw a card." (CR 701.22, 608.2d): the artifact is chosen as
/// this resolves (the ruling), and is no target.
fn plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::scry(g, item, 1)?;
    g.end_sentence();
    let untapped: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| !g.obj(id).tapped && g.chars(id).is(CardType::Artifact)).collect();
    let one = Selection::of(select::up_to(1), &[select::ARTIFACT]).called("untapped artifact");
    let Some(&artifact) = choose::select(g, item.controller, item.object, Purpose::Tap, untapped, one)?.first() else { return Ok(()) };
    g.tap(artifact);
    g.end_sentence();
    g.draw(item.controller, 1);
    Ok(())
}

/// "−2: Create two 1/1 colorless Thopter artifact creature tokens with flying. They gain haste until end of turn."
fn minus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let thopters = tokens::create(g, item.controller, &tokens::THOPTER, 2)?;
    g.end_sentence();
    instruction(g, |g| {
        for &thopter in &thopters {
            haste_until_end_of_turn(g, item.object, thopter);
        }
    });
    Ok(())
}

fn artifact_spells_cost_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    cost_reduction::spells_you_cast(q, source, player, costed, CardType::Artifact, 1)
}

pub static EMBLEM: CardDef = CardDef {
    name: "Saheeli, Filigree Master emblem",
    has_cost: false,
    statics: &[static_ability(Layer::PtModify, statics::your_artifact_creatures, statics::plus_pt::<1, 1>, "Artifact creatures you control get +1/+1")],
    cost_changes: &[artifact_spells_cost_less],
    text: "Artifact creatures you control get +1/+1\nArtifact spells you cast cost {1} less to cast.",
    ..CardDef::BLANK
};

fn minus_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), plus_one, "+1: Scry 1. You may tap an untapped artifact you control. If you do, draw a card."),
        ability(loyalty(-2), minus_two, "\u{2212}2: Create two 1/1 colorless Thopter artifact creature tokens with flying. They gain haste until end of turn."),
        ability(loyalty(-4), minus_four, "\u{2212}4: You get an emblem with \"Artifact creatures you control get +1/+1\" and \"Artifact spells you cast cost {1} less to cast.\""),
    ],
    ..oracle::SAHEELI_FILIGREE_MASTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::THOPTER, &EMBLEM];
