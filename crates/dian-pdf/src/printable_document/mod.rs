use dian::ubl::Amount;
use serde::{Deserialize, Serialize};

use crate::templates::Template;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DocumentKind {
    #[default]
    Invoice,
    ContingencyInvoice,
    CreditNote,
    DebitNote,
    SupportDocument,
    SupportDocumentAdjustment,
    Event,
    PointOfSale,
    EquivalentCreditNote,
    EquivalentDebitNote,
    Payroll,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Party {
    pub name: String,
    pub identification_number: String,
    pub dv: Option<String>,
    pub regime: String,
    pub liabilities: String,
    pub address: String,
    pub municipality: String,
    pub department: String,
    pub country: String,
    pub colombian: bool,
    pub phone: String,
    pub email: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Establishment {
    pub name: Option<String>,
    pub address: Option<String>,
    pub municipality: Option<String>,
    pub department: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Issuer {
    pub company: Party,
    pub establishment: Establishment,
    pub economic_activity: Option<String>,
    pub vat_responsibility: Option<String>,
    pub identification_type: Option<String>,
    pub ica_rate: Option<String>,
    pub special_economic_zone: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PaymentForm {
    pub form: String,
    pub method: String,
    pub duration_measure: Option<String>,
    pub due_date: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LineTax {
    pub tax_id: u32,
    pub name: String,
    pub percent: Option<Amount>,
    pub taxable_amount: Amount,
    pub tax_amount: Amount,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LineAllowanceCharge {
    pub charge_indicator: bool,
    pub reason: Option<String>,
    pub amount: Amount,
    pub base_amount: Amount,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Line {
    pub code: String,
    pub description: String,
    pub notes: Option<String>,
    pub quantity: Amount,
    pub unit_measure: String,
    pub line_extension_amount: Amount,
    pub price_amount: Amount,
    pub taxes: Vec<LineTax>,
    pub allowance_charges: Vec<LineAllowanceCharge>,
    pub lot_code: Option<String>,
    pub due_date: Option<String>,
    pub purchase_order_number: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TaxSubtotal {
    pub tax_id: u32,
    pub name: String,
    pub taxable_amount: Amount,
    pub percent: Option<Amount>,
    pub per_unit_amount: Option<Amount>,
    pub base_unit_measure: Option<Amount>,
    pub tax_amount: Amount,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AllowanceCharge {
    pub charge_indicator: bool,
    pub reason: Option<String>,
    pub amount: Amount,
    pub base_amount: Option<Amount>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MonetaryTotals {
    pub line_extension_amount: Amount,
    pub allowance_total_amount: Option<Amount>,
    pub charge_total_amount: Option<Amount>,
    pub payable_amount: Amount,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DocumentReference {
    pub number: String,
    pub unique_code: String,
    pub issue_date: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct OrderReference {
    pub id: Option<String>,
    pub issue_date: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Resolution {
    pub number: String,
    pub date: String,
    pub prefix: String,
    pub from: String,
    pub to: String,
    pub valid_from: String,
    pub valid_to: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BankAccount {
    pub description: String,
    pub number: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Export {
    pub loss_risk_responsibility_code: Option<String>,
    pub loss_risk: Option<String>,
    pub exchange_rate: Amount,
    pub declared_exchange_rate: Option<Amount>,
    pub calculation_rate: Option<Amount>,
    pub calculation_rate_date: Option<String>,
    pub destination: Option<String>,
    pub currency: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Event {
    pub code: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct HealthUser {
    pub provider_code: String,
    pub identification_number: Option<String>,
    pub first_name: Option<String>,
    pub middle_name: Option<String>,
    pub surname: Option<String>,
    pub second_surname: Option<String>,
    pub identification_type: Option<String>,
    pub contracting_payment_method: String,
    pub contract_number: String,
    pub coverage: String,
    pub authorization_numbers: String,
    pub mipres: String,
    pub mipres_delivery: String,
    pub policy_number: String,
    pub co_payment: Amount,
    pub moderating_fee: Amount,
    pub shared_payment: Amount,
    pub advance_payment: Amount,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct HealthSector {
    pub period_start_date: Option<String>,
    pub period_end_date: Option<String>,
    pub print_users: bool,
    pub users: Vec<HealthUser>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PrintableDocument {
    pub kind: DocumentKind,
    pub template: Template,
    pub prefix: String,
    pub number: String,
    pub date: String,
    pub time: String,
    pub issuer: Issuer,
    pub counterparty: Party,
    pub payment_forms: Vec<PaymentForm>,
    pub lines: Vec<Line>,
    pub taxes: Vec<TaxSubtotal>,
    pub withholdings: Vec<TaxSubtotal>,
    pub allowance_charges: Vec<AllowanceCharge>,
    pub totals: MonetaryTotals,
    pub previous_balance: Option<Amount>,
    pub billing_reference: Option<DocumentReference>,
    pub order_reference: Option<OrderReference>,
    pub unique_code: String,
    pub qr_text: String,
    pub resolution: Option<Resolution>,
    pub notes: Option<String>,
    pub head_note: Option<String>,
    pub foot_note: Option<String>,
    pub seller_name: Option<String>,
    pub currency: Option<String>,
    pub account_number: Option<String>,
    pub bank_accounts: Vec<BankAccount>,
    pub payment_confirmation: bool,
    pub export: Option<Export>,
    pub event: Option<Event>,
    pub health: Option<HealthSector>,
    #[serde(skip)]
    pub logo: Option<Vec<u8>>,
    #[serde(skip)]
    pub signature: Option<Vec<u8>>,
    #[serde(skip)]
    pub provider_logo: Option<Vec<u8>>,
    pub point_of_sale: Option<PointOfSale>,
    pub payroll: Option<Payroll>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SoftwareManufacturer {
    pub name: Option<String>,
    pub business_name: Option<String>,
    pub identification_number: Option<String>,
    pub software_name: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CashRegister {
    pub plate_number: Option<String>,
    pub location: Option<String>,
    pub cashier: Option<String>,
    pub cash_type: Option<String>,
    pub sales_code: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BuyerBenefits {
    pub code: Option<String>,
    pub name: Option<String>,
    pub points: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PointOfSale {
    pub software_manufacturer: SoftwareManufacturer,
    pub cash_register: CashRegister,
    pub buyer_benefits: BuyerBenefits,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PayrollWorker {
    pub identification_type: String,
    pub worker_type: String,
    pub worker_subtype: String,
    pub contract_type: String,
    pub code: Option<String>,
    pub salary: Amount,
    pub integral_salary: bool,
    pub high_risk_pension: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PayrollPeriod {
    pub payroll_period: String,
    pub admission_date: String,
    pub retirement_date: Option<String>,
    pub settlement_start_date: String,
    pub settlement_end_date: String,
    pub worked_time: Amount,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PayrollPayment {
    pub method: String,
    pub bank: Option<String>,
    pub account_type: Option<String>,
    pub account_number: Option<String>,
    pub dates: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PayrollConcept {
    pub concept: String,
    pub quantity: Option<String>,
    pub percentage: Option<Amount>,
    pub amount: Amount,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PayrollAdjustment {
    pub note: String,
    pub number: String,
    pub unique_code: String,
    pub issue_date: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SoftwareProvider {
    pub name: String,
    pub identification_number: String,
    pub software: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Payroll {
    pub worker: Option<PayrollWorker>,
    pub period: PayrollPeriod,
    pub payment: Option<PayrollPayment>,
    pub earnings: Vec<PayrollConcept>,
    pub deductions: Vec<PayrollConcept>,
    pub earnings_total: Amount,
    pub deductions_total: Amount,
    pub net_total: Amount,
    pub rounding: Option<Amount>,
    pub adjustment: Option<PayrollAdjustment>,
    pub software_provider: SoftwareProvider,
}
