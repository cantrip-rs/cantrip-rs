use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target player can't play lands this turn" (CR 101.2, 305.1): only the land play, of whatever land.
fn any_land(_: &dyn Query, _: &Asker, _: Target, _: ObjectId) -> bool {
    true
}

/// "Target player can't cast creature spells this turn" (CR 101.2, 601.3e): judged of the spell as it would be cast, so an
/// Adventure of a creature card, a sorcery or instant spell, is none.
fn creature_spells(q: &dyn Query, _: &Asker, _: Target, spell: ObjectId) -> bool {
    q.chars(spell).is(CardType::Creature)
}

/// "Target player can't play lands this turn if {R} was spent to cast this spell and can't cast creature spells this turn if {W}
/// was spent to cast this spell. (Do both if {R}{W} was spent.)" (CR 608.2h, 611.2a): what was spent is read from the spell as it
/// resolves, so each rule is made only for a colour spent to cast it. Nothing happens if the target is gone.
fn target_player_cant_play_lands_or_cast_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let red = g.obj(item.object).spent.get(Mana::R) >= 1;
    let white = g.obj(item.object).spent.get(Mana::W) >= 1;
    instruction(g, |g| {
        if red {
            g.add_lasting_rule(item, 0, Target::Player(player), Duration::EndOfTurn);
        }
        if white {
            g.add_lasting_rule(item, 1, Target::Player(player), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], target_player_cant_play_lands_or_cast_creatures),
    lasting_rules: &[
        LastingRule { text: "Target player can't play lands this turn.", rule: LastingRuleKind::CantBePlayedAsLand, applies: any_land },
        LastingRule { text: "Target player can't cast creature spells this turn.", rule: LastingRuleKind::CantBeCast, applies: creature_spells },
    ],
    ..oracle::MOONHOLD
};
