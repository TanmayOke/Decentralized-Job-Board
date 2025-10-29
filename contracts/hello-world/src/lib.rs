#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, String, symbol_short, Address};

// Job structure to store job posting details
#[contracttype]
#[derive(Clone)]
pub struct Job {
    pub job_id: u64,
    pub employer: Address,
    pub title: String,
    pub description: String,
    pub posted_time: u64,
    pub is_active: bool,
}

// Review structure for verified reviews
#[contracttype]
#[derive(Clone)]
pub struct Review {
    pub reviewer: Address,
    pub target: Address,
    pub rating: u32,
    pub comment: String,
    pub timestamp: u64,
}

// Symbol for job counter
const JOB_COUNT: Symbol = symbol_short!("JOB_CNT");

// Enum for mapping job_id to Job
#[contracttype]
pub enum JobBook {
    Job(u64)
}

// Enum for mapping addresses to reviews
#[contracttype]
pub enum ReviewBook {
    Review(Address, u64) // (target_address, review_index)
}

#[contract]
pub struct JobBoardContract;

#[contractimpl]
impl JobBoardContract {
    
    // Function to post a new job
    pub fn post_job(env: Env, employer: Address, title: String, description: String) -> u64 {
        employer.require_auth();
        
        let mut job_count: u64 = env.storage().instance().get(&JOB_COUNT).unwrap_or(0);
        job_count += 1;
        
        let timestamp = env.ledger().timestamp();
        
        let new_job = Job {
            job_id: job_count,
            employer: employer.clone(),
            title,
            description,
            posted_time: timestamp,
            is_active: true,
        };
        
        env.storage().instance().set(&JobBook::Job(job_count), &new_job);
        env.storage().instance().set(&JOB_COUNT, &job_count);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Job posted with ID: {}", job_count);
        job_count
    }
    
    // Function to close/deactivate a job posting
    pub fn close_job(env: Env, employer: Address, job_id: u64) {
        employer.require_auth();
        
        let mut job = Self::view_job(env.clone(), job_id);
        
        if job.employer == employer && job.is_active {
            job.is_active = false;
            env.storage().instance().set(&JobBook::Job(job_id), &job);
            env.storage().instance().extend_ttl(5000, 5000);
            log!(&env, "Job ID: {} has been closed", job_id);
        } else {
            log!(&env, "Unauthorized or job already closed");
            panic!("Cannot close job");
        }
    }
    
    // Function to submit a verified review
    pub fn submit_review(
        env: Env, 
        reviewer: Address, 
        target: Address, 
        rating: u32, 
        comment: String
    ) {
        reviewer.require_auth();
        
        if rating > 5 {
            panic!("Rating must be between 1 and 5");
        }
        
        let timestamp = env.ledger().timestamp();
        
        // Generate review index based on current timestamp for uniqueness
        let review_index = timestamp;
        
        let new_review = Review {
            reviewer: reviewer.clone(),
            target: target.clone(),
            rating,
            comment,
            timestamp,
        };
        
        env.storage().instance().set(
            &ReviewBook::Review(target.clone(), review_index), 
            &new_review
        );
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Review submitted for address");
    }
    
    // Function to view a job by ID
    pub fn view_job(env: Env, job_id: u64) -> Job {
        env.storage().instance().get(&JobBook::Job(job_id)).unwrap_or(Job {
            job_id: 0,
            employer: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            title: String::from_str(&env, "Not Found"),
            description: String::from_str(&env, "Not Found"),
            posted_time: 0,
            is_active: false,
        })
    }
}

