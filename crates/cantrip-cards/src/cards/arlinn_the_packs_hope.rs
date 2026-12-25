use cantrip_api::*;
use cantrip_mechanics::{next_creature_counter, targets, tokens};
use cantrip_oracle as oracle;

/// "Until your next turn, you may cast creature spells as though they had flash, and each creature you control enters with an
/// additional +1/+1 counter on it." (CR 702.8a, 614.1c, 611.2c): two rules of the player's, kept whatever becomes of Arlinn, and
/// over every creature that enters under their control meanwhile, not only one cast.
fn flash_and_counters_until_your_next_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        for kind in [
            EffectKind::CastAsThoughFlash(TypeSet::of(&[CardType::Creature])),
            EffectKind::ReplacementRule { card: item.ability.card, index: 0, value: 0, player: None },
        ] {
            g.add_player_effect(item.controller, item.object, kind, Duration::UntilNextTurnOf(item.controller));
        }
    });
    Ok(())
}

/// "Each creature you control enters" (CR 614.12): a permanent that would enter under the player's control as a creature, a token too.
fn a_creature_you_control_enters(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield) && z.controller == asker.controller && q.chars(z.object).is(CardType::Creature))
}

fn add_red_green(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        g.add_mana(item.controller, Mana::R, 1);
        g.add_mana(item.controller, Mana::G, 1);
    });
    Ok(())
}

/// "Until end of turn, Arlinn becomes a 5/5 Werewolf creature with trample, indestructible, and haste." (CR 205.1a, 611.2a): a
/// creature and no planeswalker, still legendary, with the abilities she has. Nothing if she has left the battlefield (CR 400.7).
fn becomes_a_werewolf(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let this = item.object;
    if !targets::permanent(g, this) {
        return Ok(());
    }
    let werewolf = g.words(item.object).subtype(Subtype::Werewolf);
    instruction(g, |g| {
        for kind in [
            EffectKind::SetTypes(TypeSet::of(&[CardType::Creature])),
            EffectKind::SetCreatureType(werewolf),
            EffectKind::SetPt(5, 5),
            EffectKind::AddKeywords(Keywords::of(&[Keyword::Trample, Keyword::Indestructible, Keyword::Haste])),
        ] {
            g.add_effect(this, this, kind, Duration::EndOfTurn);
        }
    });
    Ok(())
}

/// The nightbound face, Arlinn, the Moon's Fury. Neither +2 nor 0 is a mana ability (CR 605.1a): both are loyalty abilities.
pub static BACK: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), add_red_green, "+2: Add {R}{G}.").produces_mana(),
        ability(loyalty(0), becomes_a_werewolf, "0: Until end of turn, Arlinn becomes a 5/5 Werewolf creature with trample, indestructible, and haste."),
    ],
    ..oracle::ARLINN_THE_MOONS_FURY
};

/// The daybound face, Arlinn, the Pack's Hope.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            flash_and_counters_until_your_next_turn,
            "+1: Until your next turn, you may cast creature spells as though they had flash, and each creature you control enters with an additional +1/+1 counter on it.",
        ),
        ability(loyalty(-3), tokens::create_two_wolves, "\u{2212}3: Create two 2/2 green Wolf creature tokens."),
    ],
    granted_replacements: &[granted_replacement(
        ReplacementKind::ZoneChange,
        a_creature_you_control_enters,
        next_creature_counter::add_a_counter,
        "enters with an additional +1/+1 counter on it",
    )
    .text("each creature you control enters with an additional +1/+1 counter on it.")],
    back: Some(&BACK),
    ..oracle::ARLINN_THE_PACKS_HOPE
};

pub static EXTRA: &[&CardDef] = &[&tokens::WOLF];
