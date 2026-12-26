use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, library, select};
use cantrip_oracle as oracle;

/// "Target enchantment, tapped artifact, or tapped creature" (CR 115.1): "tapped" is said of the artifact and of the creature, not
/// of the enchantment.
fn enchantment_or_tapped_artifact_or_creature(q: &dyn Query, _: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    let (obj, chars) = (q.obj(id), q.chars(id));
    q.is_on_battlefield(id)
        && (chars.is(CardType::Enchantment) || obj.tapped && (chars.is(CardType::Artifact) || chars.is(CardType::Creature)))
}

const ARTIFACT_OR_CREATURE_CARD: select::Selection = select::Selection::of(select::up_to(1), &[select::ARTIFACT_OR_CREATURE]).called("artifact or creature");

/// −8: "Search your library for an artifact or creature card, put it onto the battlefield, then shuffle. It gains haste. Return it to
/// your hand at the beginning of the next end step." (CR 701.23, 611.2c, 603.7): a noncreature artifact gains haste too, and it is
/// returned only if it is still the same object (CR 603.7c).
fn find_an_artifact_or_creature_for_the_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let entered = library::find_to_battlefield(g, item.controller, item.object, ARTIFACT_OR_CREATURE_CARD, false)?;
    for permanent in entered {
        g.end_sentence();
        effects::gain_haste(g, item.object, permanent);
        g.end_sentence();
        delayed::at_next_end_step(g, item, 0, Target::Object(permanent));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), |g, item| effects::may_discard_to_draw(g, item, 1), "+2: You may discard a card. If you do, draw a card."),
        ability(loyalty(-2), effects::exile_first_target, "\u{2212}2: Exile target enchantment, tapped artifact, or tapped creature.")
            .targets(&[target(enchantment_or_tapped_artifact_or_creature)]),
        ability(
            loyalty(-8),
            find_an_artifact_or_creature_for_the_turn,
            "\u{2212}8: Search your library for an artifact or creature card, put it onto the battlefield, then shuffle. It gains haste. Return it to your hand at the beginning of the next end step.",
        ),
    ],
    delayed: &[delayed_trigger(delayed::return_subject_to_hand, "Return it to your hand at the beginning of the next end step.")],
    ..oracle::NAHIRI_THE_HARBINGER
};
