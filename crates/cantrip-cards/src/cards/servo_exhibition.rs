use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create two 1/1 colorless Servo artifact creature tokens." (CR 111.2, 701.7a)
fn two_servos(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SERVO, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], two_servos), ..oracle::SERVO_EXHIBITION };

pub static EXTRA: &[&CardDef] = &[&tokens::SERVO];
