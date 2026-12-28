use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target artifact and/or non-Aura enchantment cards each with mana value X or less from your graveyard" (CR 115.1, 202.3): an artifact
/// card is one whatever else it is. A quality of each target, judged with the X announced, again as it resolves (CR 608.2b).
fn artifact_or_non_aura_enchantment_card(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let artifact = targets::card_in_your_graveyard(q, asker, t, &[CardType::Artifact]);
    let enchantment = targets::card_in_your_graveyard(q, asker, t, &[CardType::Enchantment]);
    t.object().is_some_and(|id| {
        (artifact || (enchantment && !q.chars(id).has_subtype(Subtype::Aura))) && targets::mana_value_is_x_or_less(q, id)
    })
}

/// "If X is 6 or more, those permanents are 4/4 creatures in addition to their other types." (CR 205.1b, 611.2e, 613.4b): they enter as
/// that, and stay so for as long as they are those objects.
static AS_A_FOUR_FOUR_CREATURE: EntersAs =
    EntersAs { adds_types: TypeSet::of(&[CardType::Creature]), power_toughness: Some((4, 4)), ..EntersAs::NONE };

/// "Return up to X target artifact and/or non-Aura enchantment cards each with mana value X or less from your graveyard to the
/// battlefield." The targets still legal enter at once (CR 110.2a, 608.2b).
fn dance(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<(ObjectId, PlayerId)> = targets::legal_objects(g, item).into_iter().map(|card| (card, item.controller)).collect();
    if item.x >= 6 {
        g.put_all_onto_battlefield_becoming(&cards, item, &AS_A_FOUR_FOUR_CREATURE, &[])?;
    } else {
        g.put_all_onto_battlefield(&cards)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[TargetSpec { min: 0, max: TargetSpec::COUNTED, ..target(artifact_or_non_aura_enchantment_card) }
            .labelled("Artifact and non-Aura enchantment cards to return to the battlefield")],
        dance,
    ),
    ..oracle::DANCE_OF_THE_MANSE
};
