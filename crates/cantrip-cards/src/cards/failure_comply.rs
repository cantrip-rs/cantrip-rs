use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

pub static FAILURE: CardDef = CardDef { spell: spell(&[targets::SPELL], effects::return_target_spell_to_hand), ..oracle::FAILURE };

/// "Choose a card name. Until your next turn, your opponents can't cast spells with the chosen name." (CR 201.4, 611.2a, 611.2c):
/// the name is chosen as this resolves, any card name, and the rule binds each player who is an opponent then, carrying the name.
fn choose_a_name_your_opponents_cant_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(name) = effects::name_a_card(g, item, NameKind::ANY, None)? else { return Ok(()) };
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    instruction(g, |g| {
        for opponent in opponents {
            g.add_lasting_rule_with_value(item, 0, Target::Player(opponent), u32::from(name.0), Duration::UntilNextTurnOf(item.controller));
        }
    });
    Ok(())
}

/// "Spells with the chosen name" (CR 201.2a, 709.4a): the spell as it would be cast, so the other half of a split card has its own
/// name (the ruling).
fn named_as_chosen(q: &dyn Query, _: &Asker, _: Target, spell: ObjectId) -> bool {
    library::object_has_name(q, spell, CardId(q.replacement_value() as u16))
}

pub static COMPLY: CardDef = CardDef {
    spell: spell(&[], choose_a_name_your_opponents_cant_cast),
    lasting_rules: &[LastingRule {
        text: "Until your next turn, your opponents can't cast spells with the chosen name.",
        rule: LastingRuleKind::CantBeCast,
        applies: named_as_chosen,
    }],
    ..oracle::COMPLY
};

pub static CARD: CardDef = CardDef { split: Some((&FAILURE, &COMPLY)), ..oracle::FAILURE_COMPLY };
pub static EXTRA: &[&CardDef] = &[&FAILURE, &COMPLY];
