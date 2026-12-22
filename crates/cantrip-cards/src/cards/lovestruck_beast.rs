use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "This creature can't attack unless you control a 1/1 creature." (CR 508.1c): judged as attackers are declared, for the Beast
/// alone; the Beast itself is a 5/5, so it never counts toward the 1/1.
fn cant_attack_unless_you_control_a_1_1(q: &dyn Query, asker: &Asker, attacker: ObjectId, _: Target) -> bool {
    if attacker != asker.source {
        return true;
    }
    q.state().battlefield().iter().copied().any(|id| {
        q.controller(id) == asker.controller
            && q.chars(id).is(CardType::Creature)
            && q.chars(id).power == Some(1)
            && q.chars(id).toughness == Some(1)
    })
}

/// The Adventure, Heart's Desire: "Create a 1/1 white Human creature token." (CR 111.1)
fn create_a_human(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::HUMAN, 1)?;
    Ok(())
}

pub static HEARTS_DESIRE_CARD: CardDef = CardDef {
    spell: spell(&[], create_a_human),
    ..oracle::HEARTS_DESIRE
};

pub static CARD: CardDef = CardDef {
    attack_rules: &[cant_attack_unless_you_control_a_1_1],
    adventure: Some(&HEARTS_DESIRE_CARD),
    ..oracle::LOVESTRUCK_BEAST
};

pub static EXTRA: &[&CardDef] = &[&HEARTS_DESIRE_CARD, &tokens::HUMAN];
