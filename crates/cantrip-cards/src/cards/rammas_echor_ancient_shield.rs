use cantrip_api::*;
use cantrip_mechanics::effects::draw_a_card;
use cantrip_mechanics::tokens::{self, WALL_0_3_WHITE_DEFENDER};
use cantrip_mechanics::triggers::{self, BEGINNING_OF_YOUR_COMBAT, YOU_CAST_YOUR_SECOND_SPELL};
use cantrip_oracle as oracle;

/// "Draw a card, then create a 0/3 white Wall creature token with defender" (CR 121.1, 111.1, 608.2c).
fn draw_then_wall(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    draw_a_card(g, item)?;
    g.end_sentence();
    tokens::create(g, item.controller, &WALL_0_3_WHITE_DEFENDER, 1)?;
    Ok(())
}

/// "Creatures you control with defender gain exalted until end of turn" (CR 611.2c, 702.83a): the creatures with defender as this
/// resolves, each gaining its own instance, one instruction. The granted exalted is the card's delayed ability 0.
fn defenders_gain_exalted(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let defenders: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && chars.keywords.has(Keyword::Defender)
        })
        .collect();
    let this = g.card_id(&CARD);
    instruction(g, |g| {
        for creature in defenders {
            g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(this, 0)), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    delayed: &[triggers::EXALTED],
    abilities: &[
        triggered(YOU_CAST_YOUR_SECOND_SPELL, draw_then_wall, "Whenever you cast your second spell each turn, draw a card, then create a 0/3 white Wall creature token with defender."),
        triggered(BEGINNING_OF_YOUR_COMBAT, defenders_gain_exalted, "At the beginning of combat on your turn, creatures you control with defender gain exalted until end of turn."),
    ],
    ..oracle::RAMMAS_ECHOR_ANCIENT_SHIELD
};

pub static EXTRA: &[&CardDef] = &[&WALL_0_3_WHITE_DEFENDER];
