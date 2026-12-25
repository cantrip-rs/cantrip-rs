use cantrip_api::*;
use cantrip_mechanics::{choose, lasting_rules, select, targets, your_turn};
use cantrip_oracle as oracle;

/// Numbers in `lasting_rules`.
const OTHERS_CANT_ATTACK: u8 = 0;
const CHOSEN_ATTACK: u8 = 1;

/// "The chosen creatures attack if able" (CR 508.1d): the creature the rule is about, during the turn of the player who chose it.
fn chosen(q: &dyn Query, asker: &Asker, about: Target, id: ObjectId) -> bool {
    let active = q.state().turn.active;
    about == Target::Object(id) && lasting_rules::choices_made_by(q, asker.source, &CARD).iter().any(|(player, chosen)| *player == active && chosen.contains(&id))
}

/// "Target opponent chooses any number of creatures they control. During that player's next turn, the chosen creatures attack if able,
/// and other creatures can't attack. At the beginning of that turn's end step, destroy each of the chosen creatures that didn't
/// attack this turn" (CR 608.2d, 611.2a, 603.7): the choice, none being one, is made as the ability resolves. The rules last to the end of that
/// turn, whatever becomes of this creature.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let creatures: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let chosen = choose::select(g, player, item.object, Purpose::Choose, creatures, select::creature_permanents(select::ANY_NUMBER))?;
    g.end_sentence();
    lasting_rules::about_a_choice(g, item, player, &chosen, [OTHERS_CANT_ATTACK, CHOSEN_ATTACK], Duration::EndOfNextTurnOf(player));
    g.end_sentence();
    let after = g.state().turn.number;
    g.delayed_trigger_about(
        DelayedWhen::NextTurnStep { step: Step::End, player, after },
        item.object,
        item.controller,
        AbilityRef::delayed(item.ability.card, 0),
        &chosen,
    );
    Ok(())
}

/// "Destroy each of the chosen creatures that didn't attack this turn" (CR 508.1, 701.8a): those declared as attackers are spared, the rest
/// are destroyed at once.
fn destroy_those_that_didnt_attack(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let idle: Vec<ObjectId> = g.event_objects(item).iter().copied().filter(|&id| !g.attacked_this_turn(id)).collect();
    g.destroy_all(&idle);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        effect,
        "{T}: Target opponent chooses any number of creatures they control. During that player's next turn, the chosen creatures attack if able, and other creatures can't attack. At the beginning of that turn's end step, destroy each of the chosen creatures that didn't attack this turn. Activate only during your turn.",
    )
    .targets(&[targets::OPPONENT])
    .condition(your_turn)],
    lasting_rules: &[
        LastingRule {
            text: "During that player's next turn, the chosen creatures attack if able, and other creatures can't attack.",
            rule: LastingRuleKind::CantAttack,
            applies: |q, asker, about, id| lasting_rules::not_chosen_on_their_turn(q, asker, &CARD, about, id),
        },
        LastingRule {
            text: "During that player's next turn, the chosen creatures attack if able, and other creatures can't attack.",
            rule: LastingRuleKind::MustAttack,
            applies: chosen,
        },
    ],
    delayed: &[delayed_trigger(
        destroy_those_that_didnt_attack,
        "At the beginning of that turn's end step, destroy each of the chosen creatures that didn't attack this turn.",
    )],
    ..oracle::ORACLE_EN_VEC
};
