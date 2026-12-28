use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each legendary creature you control. They gain [keyword] until end of turn." (CR 122.1, 101.4,
/// 608.2c, 611.2c): the legendary creatures its controller controls as it resolves, their counters put at once; "they" are
/// those same creatures, none that becomes legendary or enters later.
fn counter_and_grant_your_legendary_creatures(g: &mut dyn Game, item: &StackItem, keyword: Keyword) {
    let creatures: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && chars.supertypes.legendary
        })
        .collect();
    effects::counters_on_each(g, &creatures, CounterKind::PlusOne, 1);
    g.end_sentence();
    instruction(g, |g| {
        for id in creatures {
            effects::gain_until_end_of_turn(g, item.object, id, keyword);
        }
    });
}

fn grow_them_with_vigilance(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counter_and_grant_your_legendary_creatures(g, item, Keyword::Vigilance);
    Ok(())
}

fn grow_them_with_menace(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counter_and_grant_your_legendary_creatures(g, item, Keyword::Menace);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::White as u8 }>),
            grow_them_with_vigilance,
            "Whenever you cast a white spell, put a +1/+1 counter on each legendary creature you control. They gain vigilance until end of turn.",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Black as u8 }>),
            grow_them_with_menace,
            "Whenever you cast a black spell, put a +1/+1 counter on each legendary creature you control. They gain menace until end of turn.",
        ),
    ],
    ..oracle::ARDBERT_WARRIOR_OF_DARKNESS
};
