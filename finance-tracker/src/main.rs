
use std::io;

fn main() {

    println!("=================================");
    println!("     PERSONAL FINANCE TRACKER");
    println!("=================================");

    // Get monthly income
    println!("Enter your monthly income:");

    let mut income_input = String::new();

    io::stdin()
        .read_line(&mut income_input)
        .expect("Failed to read income");

    let monthly_income: f64 = income_input
        .trim()
        .parse()
        .expect("Please enter a valid number");

    // Get monthly expenses
    println!("Enter your monthly expenses:");

    let mut expense_input = String::new();

    io::stdin()
        .read_line(&mut expense_input)
        .expect("Failed to read expenses");

    let monthly_expenses: f64 = expense_input
        .trim()
        .parse()
        .expect("Please enter a valid number");

        // Get monthly investment
    println!("Enter your monthly investment:");

    let mut investment_input = String::new();

    io::stdin()
        .read_line(&mut investment_input)
        .expect("Failed to read investment");

    let monthly_investment: f64 = investment_input
        .trim()
        .parse()
        .expect("Please enter a valid number");

    // Calculate savings
    let monthly_savings = monthly_income - monthly_expenses;

    let remaining_money = monthly_savings - monthly_investment;

    let savings_rate = (monthly_savings / monthly_income) * 100.0;

    // Display results
    println!("=================================");
    println!("       FINANCIAL SUMMARY");
    println!("=================================");

    println!("Monthly Income: Rs. {:.2}", monthly_income);
    println!("Monthly Expenses: Rs. {:.2}", monthly_expenses);
    println!("Monthly Savings: Rs. {:.2}", monthly_savings);
    println!("Monthly Investment: Rs. {:.2}", monthly_investment);
    println!("Remaining Money after Investment: Rs. {:.2}", remaining_money);
    println!("Savings Rate: {:.2}%", savings_rate);

    println!("=================================");
}
