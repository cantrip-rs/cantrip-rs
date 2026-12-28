use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control, tokens, triggers::CREATURE_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

/// The 1/1 black Thrull creature token (CR 111.1, 111.4).
static THRULL_1_1: CardDef = CardDef { power: Some(1), toughness: Some(1), ..tokens::THRULL };

/// "Create X 1/1 black Thrull creature tokens, where X is that spell's mana value." (CR 202.3e, 608.2h): the mana value it has
/// on the stack, or last had there.
fn breed(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let x = g.mana_value(spell);
    tokens::create(g, item.controller, &THRULL_1_1, x)?;
    Ok(())
}

/// "When you control seven or more Thrulls" (CR 603.8): permanents of any origin with the subtype, a word of this card's text
/// (CR 612.2).
fn seven_thrulls(q: &dyn Query, asker: &Asker) -> bool {
    let thrull = q.words(asker.source).subtype(Subtype::Thrull);
    permanents_with_subtype_you_control(q, asker.controller, thrull) >= 7
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            CREATURE_SPELL_YOU_CAST,
            breed,
            "Whenever you cast a creature spell, create X 1/1 black Thrull creature tokens, where X is that spell's mana value.",
        ),
        state_triggered(seven_thrulls, effects::sacrifice_self, "When you control seven or more Thrulls, sacrifice Endrek Sahr."),
    ],
    ..oracle::ENDREK_SAHR_MASTER_BREEDER
};

pub static EXTRA: &[&CardDef] = &[&THRULL_1_1];
