use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::statics::{base_pt, your_creature_tokens};
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

const TRANSFORM_STITCHER: Question = Question::new("TransformPoppetStitcher", "transform Poppet Stitcher?", "It becomes Poppet Factory", "Transform", "Don't transform");
const TRANSFORM_FACTORY: Question = Question::new("TransformPoppetFactory", "transform Poppet Factory?", "It becomes Poppet Stitcher", "Transform", "Don't transform");

/// "If you control three or more creature tokens" (CR 603.4): asked as the upkeep begins and again as the ability resolves.
fn you_control_three_creature_tokens(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().filter(|&id| q.obj(id).token && q.chars(id).is(CardType::Creature)).count() >= 3
}

/// "You may transform this creature" and "you may transform this artifact" (CR 701.27g): nothing if the permanent has left or
/// has transformed since the ability went on the stack.
fn may_transform(g: &mut dyn Game, item: &StackItem, question: &'static Question) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(question))? {
        g.transform_by(item.object, item)?;
    }
    Ok(())
}

fn may_transform_stitcher(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    may_transform(g, item, &TRANSFORM_STITCHER)
}

fn may_transform_factory(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    may_transform(g, item, &TRANSFORM_FACTORY)
}

/// "Creature tokens you control lose all abilities and have base power and toughness 3/3." (CR 613.1f, 613.4b, 613.6): one
/// ability in layers 6 and 7b, over the same tokens in both.
const FACTORY_TEXT: &str = "Creature tokens you control lose all abilities and have base power and toughness 3/3.";

pub static BACK: CardDef = CardDef {
    statics: &[loses_all_abilities(your_creature_tokens, FACTORY_TEXT), static_ability(Layer::PtSet, your_creature_tokens, base_pt::<3, 3>, FACTORY_TEXT).continues()],
    abilities: &[triggered(triggers::YOUR_UPKEEP, may_transform_factory, "At the beginning of your upkeep, you may transform this artifact.")],
    ..oracle::POPPET_FACTORY
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::INSTANT_OR_SORCERY_YOU_CAST,
            tokens::create_a_decayed_zombie,
            "Whenever you cast an instant or sorcery spell, create a 2/2 black Zombie creature token with decayed.",
        ),
        triggered(
            triggers::YOUR_UPKEEP,
            may_transform_stitcher,
            "At the beginning of your upkeep, if you control three or more creature tokens, you may transform this creature.",
        )
        .condition(you_control_three_creature_tokens),
    ],
    back: Some(&BACK),
    ..oracle::POPPET_STITCHER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_DECAYED];
