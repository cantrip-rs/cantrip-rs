use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Lands you don't control" (CR 109.4), asked as one would be tapped: whoever controls it then, and one that enters later in the
/// turn too (CR 611.2c).
fn land_the_player_does_not_control(q: &dyn Query, _: &Asker, about: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Land) && about.player().is_some_and(|you| q.controller(id) != you)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| {
        g.add_lasting_rule(item, 0, Target::Player(item.controller), Duration::EndOfTurn);
        Ok(())
    }),
    lasting_rules: &[LastingRule {
        text: "Until end of turn, you may tap lands you don't control for mana. Spend this mana only to cast spells.",
        rule: LastingRuleKind::MayTapForManaToCastSpells,
        applies: land_the_player_does_not_control,
    }],
    ..oracle::PIRACY
};
