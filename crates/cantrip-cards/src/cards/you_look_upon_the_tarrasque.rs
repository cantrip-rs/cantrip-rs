use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, targets};
use cantrip_oracle as oracle;

/// Combat damage to you and creatures you control as it would be dealt (CR 615.1), a creature that came under your control after the
/// spell resolved included (CR 611.2c is about effects that change characteristics or control).
fn combat_damage_to_you_and_your_creatures(q: &dyn Query, asker: &Asker, _: ObjectId, d: &DamageEvent) -> bool {
    d.combat && (d.target == Target::Player(asker.controller) || prevention::damage_to_creatures_you_control(q, asker, d))
}

/// "All creatures your opponents control able to block that creature this turn do so." (CR 509.1c)
fn an_opponents_creature(q: &dyn Query, asker: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && q.controller(id) != asker.controller
}

fn gather_your_courage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::target_creature_gets_and_gains_indestructible::<5, 5>(g, item)?;
    g.end_sentence();
    g.add_lasting_rule(item, 0, Target::Object(creature), Duration::EndOfTurn);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(
        |g, item| {
            prevention::this_turn(g, item, Target::None, 0, Shield::All);
            Ok(())
        },
        "Run and Hide \u{2014} Prevent all combat damage that would be dealt to you and creatures you control this turn.",
    ),
    mode(
        gather_your_courage,
        "Gather Your Courage \u{2014} Target creature gets +5/+5 and gains indestructible until end of turn. All creatures your opponents control able to block that creature this turn do so.",
    )
    .targets(&[targets::CREATURE]),
]);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    granted_preventions: &[GrantedPreventionDef {
        hint: "Prevent all combat damage to you and creatures you control this turn",
        applies: combat_damage_to_you_and_your_creatures,
        ..prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt to you and creatures you control this turn.")
    }],
    lasting_rules: &[LastingRule {
        text: "All creatures your opponents control able to block that creature this turn do so.",
        rule: LastingRuleKind::MustBlockTheOneNamed,
        applies: an_opponents_creature,
    }],
    ..oracle::YOU_LOOK_UPON_THE_TARRASQUE
};
