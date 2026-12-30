use cantrip_api::*;
use cantrip_mechanics::regenerate;
use cantrip_oracle as oracle;

/// "Until end of turn, creatures you control gain "{1}: Regenerate this creature."" (CR 611.2a): the creatures you control as this
/// resolves get the card's delayed ability 0 until the end of the turn; a creature that comes under your control later does not.
fn creatures_you_control_gain_regenerate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for creature in creatures {
            g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], creatures_you_control_gain_regenerate),
    // The granted ability (the card's delayed ability 0): the creature it is on regenerates.
    delayed: &[ability(cost("{1}"), regenerate::this_effect, "{1}: Regenerate this creature.")],
    ..oracle::RESUSCITATE
};
