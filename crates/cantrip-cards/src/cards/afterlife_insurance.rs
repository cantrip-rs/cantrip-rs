use cantrip_api::*;
use cantrip_mechanics::{afterlife, effects, tokens};
use cantrip_oracle as oracle;

/// "Creatures you control gain afterlife 1 until end of turn. Draw a card." (CR 702.135a-b, 611.2c): the creatures there are
/// as this resolves, each gaining one more instance of the ability.
fn insure_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let this = g.card_id(&CARD);
    instruction(g, |g| {
        for creature in creatures {
            g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(this, 0)), Duration::EndOfTurn);
        }
    });
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], insure_and_draw),
    delayed: &[afterlife::trigger::<1>("Afterlife 1")],
    ..oracle::AFTERLIFE_INSURANCE
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_BLACK_FLYING_SPIRIT];
