use cantrip_api::*;
use cantrip_mechanics::{
    cards_in_hand, choose, effects, exile_this_then_return_it_front_face_up, exile_this_then_return_it_transformed_under_its_owners_control, triggers,
};
use cantrip_oracle as oracle;

/// "Whenever you cast a noncreature spell with mana value 3 or greater" (CR 601.2i, 202.3e): the value of the spell as it was cast, the
/// number chosen for an {X} in its cost included.
fn you_cast_a_noncreature_spell_of_mana_value_3_or_greater(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if q.mana_value(*spell) >= 3 => triggers::noncreature_spell_you_cast_about_it(q, me, event),
        _ => None,
    }
}

/// "Draw cards equal to the number of cards in your hand. You have no maximum hand size for as long as you control this Saga." (CR
/// 121.1, 402.2, 611.2b): the hand is counted once, as the ability resolves. Your maximum hand size does not change if you no longer
/// control the Saga by then (the 2023-04-14 ruling).
fn double_your_hand_with_no_maximum(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hand = cards_in_hand(g, item.controller) as u32;
    g.draw(item.controller, hand);
    g.end_sentence();
    g.add_effect(item.object, item.object, EffectKind::MaximumHandSize(None), Duration::WhileSourceControlled);
    Ok(())
}

/// "Return all non-Phyrexian creatures to their owners' hands." (CR 400.3): every one on the battlefield, whoever controls it, at once.
fn return_the_non_phyrexians(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let phyrexian = g.words(item.object).subtype(Subtype::Phyrexian);
    let creatures: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && !chars.has_subtype(phyrexian)
        })
        .collect();
    g.return_to_hand(&creatures);
    Ok(())
}

/// "You may cast any number of spells from your hand without paying their mana costs. Exile this Saga, then return it to the battlefield
/// (front face up)." (CR 608.2g): the spells are cast one by one as this resolves, and the Saga is back before any of them resolves.
fn cast_from_your_hand_free_then_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hand: Vec<ObjectId> = g.hand_of(item.controller).iter().copied().collect();
    choose::cast_any_number_free(g, item.controller, item.object, &hand)?;
    exile_this_then_return_it_front_face_up(g, item)
}

/// "Only if you have seven or more cards in hand" (CR 602.5b): asked as the ability is activated and not again.
fn seven_or_more_cards_in_your_hand(q: &dyn Query, asker: &Asker) -> bool {
    cards_in_hand(q, asker.controller) >= 7
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        chapter(
            1,
            double_your_hand_with_no_maximum,
            "I \u{2014} Draw cards equal to the number of cards in your hand. You have no maximum hand size for as long as you control this Saga.",
        ),
        chapter(2, return_the_non_phyrexians, "II \u{2014} Return all non-Phyrexian creatures to their owners' hands."),
        chapter(
            3,
            cast_from_your_hand_free_then_return,
            "III \u{2014} You may cast any number of spells from your hand without paying their mana costs. Exile this Saga, then return it to the battlefield (front face up).",
        ),
    ],
    ..oracle::THE_GREAT_SYNTHESIS
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward::<2>("Ward {2}"),
        triggered(
            when_asked(EventMask::SPELL_CAST, you_cast_a_noncreature_spell_of_mana_value_3_or_greater),
            effects::draw_a_card,
            "Whenever you cast a noncreature spell with mana value 3 or greater, draw a card.",
        ),
        ability(
            cost("{3}{U}"),
            exile_this_then_return_it_transformed_under_its_owners_control,
            "{3}{U}: Exile Jin-Gitaxias, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery and only if you have seven or more cards in hand.",
        )
        .condition(seven_or_more_cards_in_your_hand)
        .sorcery_speed(),
    ],
    back: Some(&BACK),
    ..oracle::JIN_GITAXIAS
};
