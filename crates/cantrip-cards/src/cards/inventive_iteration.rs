use cantrip_api::*;
use cantrip_mechanics::{choose, effects, exile_this_then_return_it_transformed, select, targets, triggers};
use cantrip_oracle as oracle;

/// "Return an artifact card from your graveyard to your hand. If you can't, draw a card." (CR 608.2c, 608.2d): no target, so the card
/// is chosen as this resolves, and one must be if there is any; only a graveyard with no artifact card in it draws.
fn return_an_artifact_or_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let graveyard = g.state().graveyard_cards(you).collect::<Vec<_>>();
    let chosen = choose::select(g, you, item.object, Purpose::PutIntoHand, graveyard, select::artifact_cards(select::as_many_as_can(1)))?;
    g.return_to_hand(&chosen);
    if chosen.is_empty() {
        g.draw(you, 1);
    }
    Ok(())
}

/// "Your opponents can't cast spells with the same mana value as that spell until your next turn" (CR 101.2, 608.2h, 611.2a): the
/// spell's mana value, X included (CR 202.3e), read as this resolves, as the spell last was on the stack if it has left it.
fn opponents_cant_cast_that_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let value = g.mana_value(spell);
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    instruction(g, |g| {
        for player in opponents {
            g.add_lasting_rule_with_value(item, 0, Target::Player(player), value, Duration::UntilNextTurnOf(item.controller));
        }
    });
    Ok(())
}

fn of_that_mana_value(q: &dyn Query, _: &Asker, _: Target, spell: ObjectId) -> bool {
    q.mana_value(spell) == q.replacement_value()
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_about_it),
        opponents_cant_cast_that_mana_value,
        "Whenever you cast a spell, your opponents can't cast spells with the same mana value as that spell until your next turn.",
    )],
    lasting_rules: &[LastingRule {
        text: "Your opponents can't cast spells with the same mana value as that spell until your next turn.",
        rule: LastingRuleKind::CantBeCast,
        applies: of_that_mana_value,
    }],
    ..oracle::LIVING_BREAKTHROUGH
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::return_first_target_to_hand, "I \u{2014} Return up to one target creature or planeswalker to its owner's hand.")
            .targets(&[targets::CREATURE_OR_PLANESWALKER.optional()]),
        chapter(2, return_an_artifact_or_draw, "II \u{2014} Return an artifact card from your graveyard to your hand. If you can't, draw a card."),
        chapter(3, exile_this_then_return_it_transformed, "III \u{2014} Exile this Saga, then return it to the battlefield transformed under your control."),
    ],
    back: Some(&BACK),
    ..oracle::INVENTIVE_ITERATION
};
