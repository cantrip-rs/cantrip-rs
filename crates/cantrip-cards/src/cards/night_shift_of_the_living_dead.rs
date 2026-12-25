use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The 2/2 black Zombie Employee creature token (CR 111.4).
pub static ZOMBIE_EMPLOYEE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    ..token!(Zombie Employee)
};

/// "Whenever you roll a 6" (CR 706.2): the result, after every modifier, whatever the die's sides.
fn you_roll_a_six(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::DieRolled { player, result: 6, .. } if *player == me.controller => Fired::PLAIN,
        _ => None,
    }
}

fn create_a_zombie_employee(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ZOMBIE_EMPLOYEE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "After you roll a die, you may pay 1 life. If you do, increase or decrease the result by 1. Do this only once each turn."
    // (CR 706.2a, 119.4, 603.2h)
    roll_modifiers: &[RollModifier {
        applies: |g, me, player| player == me.controller && g.payable_resolution_life(player) >= 1,
        pay: |g, me| {
            g.pay_life(me.controller, 1);
            Ok(true)
        },
        cost: "Pay 1 life",
        once_each_turn: true,
    }],
    abilities: &[triggered(
        when_asked(EventMask::DIE_ROLLED, you_roll_a_six),
        create_a_zombie_employee,
        "Whenever you roll a 6, create a 2/2 black Zombie Employee creature token.",
    )],
    ..oracle::NIGHT_SHIFT_OF_THE_LIVING_DEAD
};

pub static EXTRA: &[&CardDef] = &[&ZOMBIE_EMPLOYEE];
