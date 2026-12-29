use cantrip_api::*;
use cantrip_mechanics::{commander, copy, delayed, effects, lands, targets, triggers, untapped_subtype_you_control};
use cantrip_oracle as oracle;

const PAY_TO_COPY: Question = Question::new(
    "PayToCopy",
    "pay {cost} to create a token that's a copy of {subject}?",
    "It gains haste and is exiled at the beginning of the next end step",
    "Pay {cost}",
    "Don't pay",
);

fn may_pay_to_copy_the_wizard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(wizard) = item.subject else { return Ok(()) };
    if !g.may_pay(g.item_asker(item, item.controller), wizard, cost("{1}"), &PAY_TO_COPY)? {
        return Ok(());
    }
    let values = g.copiable_values(wizard);
    copy::create_token_copy_with_haste_exiled_at_end_step(g, item, values, 0)
}

/// Eminence (an ability word, CR 207.2c): the trigger functions in the command zone and on the battlefield (CR 113.6b) and Inalla must be
/// in either of them as it resolves too (CR 603.4). {1} is paid once for one token (CR 118.12); its haste is not copiable. Tapping five
/// Wizards is a cost without {T}, so those that came this turn can pay it (CR 302.6).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::another_nontoken_of_subtype_you_control_enters::<{ lands::sub(Subtype::Wizard) }>)
                .functions_in(ZoneKinds::of(&[ZoneKind::Command, ZoneKind::Battlefield])),
            may_pay_to_copy_the_wizard,
            "Eminence \u{2014} Whenever another nontoken Wizard you control enters, if Inalla is in the command zone or on the battlefield, you may pay {1}. If you do, create a token that's a copy of that Wizard. The token gains haste. Exile it at the beginning of the next end step.",
        )
        .condition(commander::in_the_command_zone_or_on_the_battlefield),
        ability(
            tap_untapped(5, untapped_subtype_you_control::<{ lands::sub(Subtype::Wizard) }>),
            effects::target_player_loses_life::<7>,
            "Tap five untapped Wizards you control: Target player loses 7 life.",
        )
        .targets(&[targets::PLAYER]),
    ],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile it at the beginning of the next end step.")],
    ..oracle::INALLA_ARCHMAGE_RITUALIST
};
