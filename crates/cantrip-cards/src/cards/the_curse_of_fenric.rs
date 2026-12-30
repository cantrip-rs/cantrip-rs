use cantrip_api::*;
use cantrip_mechanics::{fight, lands, targets};
use cantrip_oracle as oracle;

/// The 3/3 green Mutant creature token with deathtouch (CR 111.4, 702.2).
pub static MUTANT: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    keywords: Keywords::of(&[Keyword::Deathtouch]),
    text: "Deathtouch",
    ..token!(Mutant)
};

const LEGENDARY: Supertypes = Supertypes { basic: false, legendary: true, snow: false, world: false };

/// The name II gives and III looks for (CR 201.2).
const FENRIC: &str = "Fenric";

/// "For each player" is the controller (a slot of their own) and each opponent (a slot each, in seat order).
const YOUR_OWN: TargetSpec = targets::CREATURE_YOU_CONTROL.between(0, 1).labelled("Creature you control to destroy");
const FOR_EACH_OPPONENT: TargetSpec = targets::UP_TO_ONE_CREATURE_OF_EACH_OPPONENT.labelled("Creature {player} controls to destroy");

/// I: the targets still legal are destroyed together (CR 608.2b, 701.8a), then the player who controlled each creature really destroyed
/// (CR 608.2h) creates a Mutant, all at once (CR 111.2).
fn destroy_for_each_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let objects = targets::legal_objects(g, item);
    let controllers: Vec<(ObjectId, PlayerId)> = objects.iter().map(|&id| (id, g.controller(id))).collect();
    let destroyed = g.destroy_all(&objects);
    g.end_sentence();
    let mutant = g.card_id(&MUTANT);
    let tokens: Vec<(CardId, PlayerId)> =
        controllers.into_iter().filter(|(id, _)| destroyed.permanents().contains(id)).map(|(_, controller)| (mutant, controller)).collect();
    if !tokens.is_empty() {
        g.create_tokens_worded(&tokens, false, None, g.words(item.object))?;
    }
    Ok(())
}

/// II: "Target nontoken creature becomes a 6/6 legendary Horror creature named Fenric and loses all abilities." One effect without a
/// duration (CR 611.2a), each part in its layer (CR 613.1): it is a creature and nothing else, a Horror and nothing else (CR 205.1a),
/// legendary (CR 205.4), named Fenric (CR 612.8), and 6/6 (CR 613.4b). Its colors stay.
fn become_fenric(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let horror = g.words(item.object).subtype(Subtype::Horror);
    instruction(g, |g| {
        for kind in [
            EffectKind::AddSupertypes(LEGENDARY),
            EffectKind::SetTypes(TypeSet::of(&[CardType::Creature])),
            EffectKind::SetCreatureType(horror),
            EffectKind::SetName(FENRIC),
            EffectKind::LoseAllAbilities,
            EffectKind::SetPt(6, 6),
        ] {
            g.add_effect(item.object, creature, kind, Duration::Indefinite);
        }
    });
    Ok(())
}

/// "Another target creature named Fenric" (CR 115.1, 201.2): whatever gave it the name, and not the Mutant chosen first.
fn another_creature_named_fenric(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && !q.chosen_targets().contains(&t) && matches!(t, Target::Object(id) if q.chars(id).name == FENRIC)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, destroy_for_each_player, "I \u{2014} For each player, destroy up to one target creature that player controls. For each creature destroyed this way, its controller creates a 3/3 green Mutant creature token with deathtouch.")
            .targets(&[YOUR_OWN, FOR_EACH_OPPONENT]),
        chapter(2, become_fenric, "II \u{2014} Target nontoken creature becomes a 6/6 legendary Horror creature named Fenric and loses all abilities.")
            .targets(&[targets::NONTOKEN_CREATURE]),
        chapter(3, fight::first_target_fights_second, "III \u{2014} Target Mutant fights another target creature named Fenric.").targets(&[
            target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Mutant) }>).labelled("Mutant"),
            target(another_creature_named_fenric).labelled("Another creature named Fenric"),
        ]),
    ],
    ..oracle::THE_CURSE_OF_FENRIC
};

pub static EXTRA: &[&CardDef] = &[&MUTANT];
