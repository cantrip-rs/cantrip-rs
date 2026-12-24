use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, targets, tokens};
use cantrip_oracle as oracle;

/// The 0/2 colorless Thopter artifact creature token with flying named Ornithopter (CR 111.3, 111.4): the text gives it a name of
/// its own, so it isn't called "Thopter Token". Yotia Declares War is the only printed card that makes it.
pub static ORNITHOPTER: CardDef = CardDef {
    name: "Ornithopter",
    has_cost: false,
    colors: Some(ColorSet::NONE),
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Thopter]),
    power: Some(0),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Flying]),
    ..CardDef::BLANK
};

/// I: "Create a 0/2 colorless Thopter artifact creature token with flying named Ornithopter."
fn chapter_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ORNITHOPTER, 1)?;
    Ok(())
}

/// II: "Tap any number of untapped artifacts you control." The artifacts are chosen as the chapter resolves, from the untapped
/// artifacts its controller controls then, and tapped together (CR 701.26a). The reflexive ability ("When you do") is put on the
/// stack after, carrying the number tapped (CR 603.12), and chooses its target as it goes on the stack.
fn tap_any_number_of_artifacts_then_reflexive(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let untapped: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.controller(id) == you && !g.state().obj(id).tapped && g.chars(id).is(CardType::Artifact))
        .collect();
    let chosen = choose::select(g, you, item.object, Purpose::Tap, untapped.clone(), Selection::listed(select::ANY_NUMBER, &untapped, untapped.clone()))?;
    g.tap_together(&chosen);
    g.end_sentence();
    let this = g.card_id(&CARD);
    g.reflexive_trigger_counted(item.object, you, AbilityRef::delayed(this, 0), Target::None, chosen.len() as u32);
    Ok(())
}

/// The reflexive ability: "this Saga deals that much damage to target creature or planeswalker", that much being the number of
/// artifacts tapped (`item.x`, the count `reflexive_trigger_counted` gave it). Nothing if the target is no longer legal.
fn deal_that_much_damage_to_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    cantrip_mechanics::damage_target(g, item, 0, item.x);
    Ok(())
}

/// III: "Up to one target artifact you control becomes an artifact creature with base power and toughness 4/4 until end of turn."
/// (CR 205.1b, 613.4b): nothing with no target, or one no longer legal (CR 608.2b).
fn becomes_4_4_artifact_creature_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::first_target_becomes_artifact_creature_with_base_pt(g, item, 4, 4);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, chapter_one, "I \u{2014} Create a 0/2 colorless Thopter artifact creature token with flying named Ornithopter."),
        chapter(2, tap_any_number_of_artifacts_then_reflexive, "II \u{2014} Tap any number of untapped artifacts you control. When you do, this Saga deals that much damage to target creature or planeswalker."),
        chapter(3, becomes_4_4_artifact_creature_until_end_of_turn, "III \u{2014} Up to one target artifact you control becomes an artifact creature with base power and toughness 4/4 until end of turn.")
            .targets(&[targets::ARTIFACT_YOU_CONTROL.between(0, 1)]),
    ],
    delayed: &[delayed_trigger(deal_that_much_damage_to_target, "When you do, this Saga deals that much damage to target creature or planeswalker.").targets(&[targets::CREATURE_OR_PLANESWALKER])],
    ..oracle::YOTIA_DECLARES_WAR
};

pub static EXTRA: &[&CardDef] = &[&ORNITHOPTER];
