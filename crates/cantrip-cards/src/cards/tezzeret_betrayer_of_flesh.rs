use cantrip_api::*;
use cantrip_mechanics::{draw_then_discard_two_unless_discarding, effects, targets, tokens};
use cantrip_oracle as oracle;

/// Whether an ability of an artifact that `player` began to activate this turn comes before `ability` of `source`: one already activated
/// (mana abilities count, the ruling), or one under way, its cost being paid with this one's mana (CR 601.2g, 605.3a). The one asked
/// about may be under way itself, and none begun after it counts.
fn activated_an_artifact_before(q: &dyn Query, player: PlayerId, source: ObjectId, ability: AbilityRef) -> bool {
    let artifact = |id: ObjectId| q.chars(id).is(CardType::Artifact);
    let activated = q.history().this_turn().iter().any(|r| {
        matches!(r.event, Event::AbilityActivated { player: p, types, .. } if p == player && types.has(CardType::Artifact))
    });
    let on_the_stack = q.activation_under_way().is_some_and(|a| a.player == player && (a.source, a.ability) != (source, ability) && artifact(a.source));
    let mana: Vec<_> = q.state().agenda.iter().flat_map(|frame| frame.mana_abilities.iter()).collect();
    let this = mana.iter().rposition(|(_, s, a)| (*s, a.ability) == (source, ability)).unwrap_or(mana.len());
    activated || on_the_stack || mana[..this].iter().any(|(p, s, _)| *p == player && artifact(*s))
}

/// "The first activated ability of an artifact you activate each turn costs {2} less to activate" (CR 601.2f-g, 602.2b, 605.3a): an
/// artifact on the battlefield, whoever controls it. The first is the first *begun*. The rulings of 2022-02-18: it "reduces the cost of
/// the first activated ability of an artifact that you begin to activate each turn", the later ones cost no less "even if the first
/// ability you activated didn't cost any mana to begin with", and "this does not exclude mana abilities"; "if you begin to activate an
/// ability that costs mana before activating any mana abilities you need to pay for it, that ability will be the one to get
/// Tezzeret's discount", its total cost locked in before those are activated. CR 702.177b reads the same wording the same way.
fn first_artifact_ability_costs_two_less(q: &dyn Query, tezzeret: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Ability(source, ability, _) = costed else { return CostDelta::NONE };
    let yours = player == q.controller(tezzeret) && q.is_on_battlefield(source) && q.chars(source).is(CardType::Artifact);
    if yours && !activated_an_artifact_before(q, player, source, ability) { CostDelta::less(2) } else { CostDelta::NONE }
}

/// "Target artifact becomes an artifact creature. If it isn't a Vehicle, it has base power and toughness 4/4" (CR 611.2a): for as long as
/// the game lasts. A Vehicle has the power and toughness printed on it (CR 301.7a).
fn target_becomes_an_artifact_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(item.object, artifact, EffectKind::AddTypes(TypeSet::of(&[CardType::Artifact, CardType::Creature])), Duration::Indefinite);
    g.end_sentence();
    if !g.chars(artifact).has_subtype(g.words(item.object).subtype(Subtype::Vehicle)) {
        g.add_effect(item.object, artifact, EffectKind::SetPt(4, 4), Duration::Indefinite);
    }
    Ok(())
}

fn an_artifact_you_control_becomes_tapped(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::Tapped { permanent, .. } if q.chars(permanent).is(CardType::Artifact) && q.controller(permanent) == me.controller => Fired::PLAIN,
        _ => None,
    }
}

/// −6's emblem (CR 114.1).
pub static EMBLEM: CardDef = CardDef {
    name: "Tezzeret, Betrayer of Flesh emblem",
    has_cost: false,
    abilities: &[triggered(
        when_asked(EventMask::TAPPED, an_artifact_you_control_becomes_tapped),
        |g, item| effects::draw(g, item, 1),
        "Whenever an artifact you control becomes tapped, draw a card.",
    )],
    text: "Whenever an artifact you control becomes tapped, draw a card.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    cost_changes: &[first_artifact_ability_costs_two_less],
    abilities: &[
        ability(
            loyalty(1),
            |g, item| draw_then_discard_two_unless_discarding(g, item, 2, |card| card.is(CardType::Artifact)),
            "+1: Draw two cards. Then discard two cards unless you discard an artifact card.",
        ),
        ability(
            loyalty(-2),
            target_becomes_an_artifact_creature,
            "\u{2212}2: Target artifact becomes an artifact creature. If it isn't a Vehicle, it has base power and toughness 4/4.",
        )
        .targets(&[targets::ARTIFACT]),
        ability(
            loyalty(-6),
            |g, item| {
                tokens::create_emblem(g, item.controller, &EMBLEM);
                Ok(())
            },
            "\u{2212}6: You get an emblem with \"Whenever an artifact you control becomes tapped, draw a card.\"",
        ),
    ],
    // What +1 asks with.
    labels: &["Discard an artifact card", "Discard two cards"],
    ..oracle::TEZZERET_BETRAYER_OF_FLESH
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
