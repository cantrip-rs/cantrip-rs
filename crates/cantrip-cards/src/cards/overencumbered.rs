use cantrip_api::*;
use cantrip_mechanics::{lasting_rules, targets, tokens, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost}?", "If you don't, creatures can't attack this combat", "Pay {cost}", "Don't pay");

/// "Enchanted opponent creates a Clue token, a Food token, and a Junk token": one event. If the Aura has left, the player it last enchanted.
fn they_create_a_clue_a_food_and_a_junk(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(they) = g.obj(item.object).attached_player else { return Ok(()) };
    let tokens: Vec<(CardId, PlayerId)> = [&tokens::CLUE, &tokens::FOOD, &tokens::JUNK].into_iter().map(|def| (g.card_id(def), they)).collect();
    g.create_tokens_together(&tokens)?;
    Ok(())
}

fn beginning_of_their_combat(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    triggers::enchanted_players_step(q, source, event, Step::BeginCombat)
}

/// "That player may pay {1} for each artifact they control. If they don't, creatures can't attack this combat." (CR 118.12, 508.1c): the
/// artifacts are counted as this resolves; with none, {0} is a cost they may still decline (CR 118.5). It holds every creature, one that
/// enters later in the combat too (CR 611.2c), and a further combat phase asks again.
fn they_pay_or_creatures_cant_attack(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(they) = item.subject else { return Ok(()) };
    let artifacts = g.permanents_of(they).into_iter().filter(|&id| g.chars(id).is(CardType::Artifact)).count() as u32;
    if !g.may_pay(g.item_asker(item, they), item.object, Cost::mana(ManaCost { generic: artifacts, ..ManaCost::ZERO }), &PAY)? {
        g.add_lasting_rule(item, 0, Target::None, Duration::EndOfCombat);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::OPPONENT),
    abilities: &[
        triggered(triggers::THIS_ENTERS, they_create_a_clue_a_food_and_a_junk, "When this Aura enters, enchanted opponent creates a Clue token, a Food token, and a Junk token."),
        triggered(
            when(EventMask::STEP_BEGAN, beginning_of_their_combat),
            they_pay_or_creatures_cant_attack,
            "At the beginning of combat on enchanted opponent's turn, that player may pay {1} for each artifact they control. If they don't, creatures can't attack this combat.",
        ),
    ],
    lasting_rules: &[LastingRule { text: "Creatures can't attack this combat.", rule: LastingRuleKind::CantAttack, applies: lasting_rules::every_creature }],
    ..oracle::OVERENCUMBERED
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE, &tokens::FOOD, &tokens::JUNK];
