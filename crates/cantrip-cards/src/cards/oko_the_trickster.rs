use cantrip_api::*;
use cantrip_mechanics::{copy, effects, prevention, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, Oko becomes a copy of target creature you control. Prevent all damage that would be dealt to him this turn"
/// (CR 707.2, 615.3): no exception, so he is no planeswalker while the copy lasts and keeps his loyalty counters.
fn become_a_copy_and_prevent_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    copy::this_becomes_a_copy_of_target(g, item, |copied| copied, Duration::EndOfTurn)?;
    g.end_sentence();
    prevention::this_turn(g, item, Target::Object(item.object), 0, Shield::All);
    Ok(())
}

/// "Until end of turn, each creature you control has base power and toughness 10/10 and gains trample" (CR 613.4b, 611.2c): the
/// creatures its controller has as this resolves.
fn creatures_are_ten_ten_with_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for id in creatures {
            g.add_effect(item.object, id, EffectKind::SetPt(10, 10), Duration::EndOfTurn);
            g.add_effect(item.object, id, EffectKind::AddKeywords(Keywords::of(&[Keyword::Trample])), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::two_plus_one_counters_on_target, "+1: Put two +1/+1 counters on up to one target creature you control.")
            .targets(&[targets::CREATURE_YOU_CONTROL.optional()]),
        ability(
            loyalty(0),
            become_a_copy_and_prevent_damage,
            "0: Until end of turn, Oko becomes a copy of target creature you control. Prevent all damage that would be dealt to him this turn.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        ability(
            loyalty(-7),
            creatures_are_ten_ten_with_trample,
            "\u{2212}7: Until end of turn, each creature you control has base power and toughness 10/10 and gains trample.",
        ),
    ],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent all damage that would be dealt to him this turn.")],
    ..oracle::OKO_THE_TRICKSTER
};
