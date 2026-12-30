use cantrip_api::*;
use cantrip_mechanics::{battle_cry, prevention, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "The next time target creature would deal combat damage to one or more players this combat, prevent that damage." (CR 615.8): an effect
/// about the creature, used up by the first such damage, that no later combat of the turn sees.
fn shield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let kind = EffectKind::Prevention { card: item.ability.card, index: 0, to: Target::None, shield: Shield::NextTime };
    g.add_effect(item.object, creature, kind, Duration::EndOfCombat);
    Ok(())
}

fn its_combat_damage_to_players(_: &dyn Query, _: &Asker, creature: ObjectId, d: &DamageEvent) -> bool {
    d.combat && d.source == creature && matches!(d.target, Target::Player(_))
}

/// "If damage is prevented this way, create that many ... tokens" (CR 615.5): the player whose ability it was gets them.
fn that_many_mites(_: &mut dyn Game, asker: &Asker, _: ObjectId, prevented: &[Prevented]) -> Vec<Together> {
    vec![Together::CreateTokens { token: &tokens::PHYREXIAN_MITE, player: asker.controller, count: Prevented::total(prevented) }]
}

const TEXT: &str = "At the beginning of combat on your turn, the next time target creature would deal combat damage to one or more players this combat, prevent that damage. If damage is prevented this way, create that many 1/1 colorless Phyrexian Mite artifact creature tokens with toxic 1 and \"This token can't block.\"";

pub static CARD: CardDef = CardDef {
    abilities: &[battle_cry::TRIGGER, triggered(triggers::BEGINNING_OF_YOUR_COMBAT, shield, TEXT).targets(&[targets::CREATURE])],
    granted_preventions: &[GrantedPreventionDef {
        hint: "Prevent the combat damage it would deal to players next, and create that many Mites",
        applies: its_combat_damage_to_players,
        then: Some(PreventionThen::IfPrevented(that_many_mites)),
        ..prevention::COMBAT_DAMAGE.text("The next time target creature would deal combat damage to one or more players this combat, prevent that damage. If damage is prevented this way, create that many 1/1 colorless Phyrexian Mite artifact creature tokens with toxic 1 and \"This token can't block.\"")
    }],
    ..oracle::RIA_IVOR_BANE_OF_BLADEHOLD
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_MITE];
