use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Exile up to one target creature card from your graveyard. If you do, you lose X life and create X Clue tokens, where X is that card's mana
/// value." (CR 607.2a, 608.2c): the tokens are created together, which is not investigating (the 2025-10-02 ruling).
fn exile_a_creature_card_for_clues(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    if g.exile_with(&[card], g.linked(item), false).is_empty() {
        return Ok(());
    }
    let x = g.mana_value(card);
    g.lose_life(item.controller, x as i32);
    tokens::create_by_rule(g, item.controller, &tokens::CLUE, x, false)?;
    Ok(())
}

fn you_control_no_clues(q: &dyn Query, asker: &Asker) -> bool {
    permanents_with_subtype_you_control(q, asker.controller, Subtype::Clue) == 0
}

/// "Target card exiled with Nyla" (CR 607.2a): by this Nyla, as it is now (CR 400.7).
fn card_exiled_with_this(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.exiled_with(q.linked_to(asker)).contains(&id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            exile_a_creature_card_for_clues,
            "When Nyla enters, exile up to one target creature card from your graveyard. If you do, you lose X life and create X Clue tokens, where X is that card's mana value.",
        )
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.optional()]),
        triggered(
            triggers::YOUR_END_STEP,
            effects::return_first_target_to_hand,
            "At the beginning of your end step, if you control no Clues, return target card exiled with Nyla to its owner's hand.",
        )
        .condition(you_control_no_clues)
        .targets(&[target(card_exiled_with_this)]),
    ],
    ..oracle::NYLA_SHIRSHU_SLEUTH
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
