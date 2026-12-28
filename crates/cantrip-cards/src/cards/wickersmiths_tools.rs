use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Whenever one or more -1/-1 counters are put on a creature" (CR 122.6, 603.2c, 603.10): any player's creature, whoever
/// puts them, those it enters with included; a creature immediately after they were put. The creature is the subject, so that
/// counters put on it at once by two players are one trigger, and counters put on two creatures are two.
fn minus_one_counters_put_on_a_creature(_: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::CountersPut { object, kind: CounterKind::MinusOne, amount, types, .. } if *amount > 0 && types.has(CardType::Creature) => {
            Fired::about(Target::Object(*object))
        }
        _ => None,
    }
}

/// A tapped 2/2 colorless Scarecrow artifact creature token (CR 111.4).
pub static SCARECROW: CardDef = CardDef {
    colors: Some(ColorSet::NONE),
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    ..token!(Scarecrow)
};

/// "Create X tapped 2/2 colorless Scarecrow artifact creature tokens, where X is the number of charge counters on this
/// artifact." (CR 608.2h, 111.1): X is counted once, as this resolves (its ruling), as the artifact last existed on the
/// battlefield, its cost having sacrificed it.
fn create_scarecrows(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.obj(item.object).counters(CounterKind::Charge) as u32;
    tokens::create_tapped(g, item.controller, &SCARECROW, x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::COUNTERS, minus_one_counters_put_on_a_creature),
            effects::counters_on_self::<{ CounterKind::Charge as usize }, 1>,
            "Whenever one or more -1/-1 counters are put on a creature, put a charge counter on this artifact.",
        )
        .sums_per_subject(),
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        ability(
            cost("{5}").and(TAP).and(SACRIFICE_THIS),
            create_scarecrows,
            "{5}, {T}, Sacrifice this artifact: Create X tapped 2/2 colorless Scarecrow artifact creature tokens, where X is the number of charge counters on this artifact.",
        ),
    ],
    ..oracle::WICKERSMITHS_TOOLS
};

pub static EXTRA: &[&CardDef] = &[&SCARECROW];
