#!/bin/bash

# Test script for Sentinel ingestion API
# Tests various event types and formats

set -e

API_URL="${API_URL:-http://localhost:8080}"
PROJECT_ID="${PROJECT_ID:-1}"

echo "🧪 Testing Sentinel Ingestion API"
echo "================================="
echo "API URL: $API_URL"
echo "Project ID: $PROJECT_ID"
echo ""

# Test 1: Simple error event
echo "📝 Test 1: Simple error event"
curl -X POST "$API_URL/api/$PROJECT_ID/store/" \
  -H "Content-Type: application/json" \
  -d '{
    "event_id": "12345678901234567890123456789012",
    "timestamp": "2024-01-15T12:00:00Z",
    "platform": "javascript",
    "level": "error",
    "message": "Test error message",
    "logger": "javascript",
    "environment": "development",
    "release": "1.0.0",
    "tags": {
      "browser": "Chrome",
      "os": "macOS"
    }
  }' | jq '.'

echo -e "\n✅ Test 1 complete\n"
sleep 1

# Test 2: Error with exception and stack trace
echo "📝 Test 2: Error with exception and stack trace"
curl -X POST "$API_URL/api/$PROJECT_ID/store/" \
  -H "Content-Type: application/json" \
  -d '{
    "event_id": "22345678901234567890123456789012",
    "timestamp": "2024-01-15T12:01:00Z",
    "platform": "javascript",
    "level": "error",
    "exception": {
      "values": [{
        "type": "TypeError",
        "value": "Cannot read property \"foo\" of undefined",
        "stacktrace": {
          "frames": [
            {
              "filename": "app.js",
              "function": "handleClick",
              "lineno": 42,
              "colno": 15,
              "in_app": true
            },
            {
              "filename": "react-dom.js",
              "function": "onClick",
              "lineno": 1234,
              "in_app": false
            }
          ]
        }
      }]
    },
    "environment": "production",
    "release": "1.0.1",
    "user": {
      "id": "user123",
      "email": "test@example.com",
      "username": "testuser"
    },
    "tags": {
      "browser": "Firefox",
      "os": "Windows"
    }
  }' | jq '.'

echo -e "\n✅ Test 2 complete\n"
sleep 1

# Test 3: Error with breadcrumbs
echo "📝 Test 3: Error with breadcrumbs"
curl -X POST "$API_URL/api/$PROJECT_ID/store/" \
  -H "Content-Type: application/json" \
  -d '{
    "event_id": "32345678901234567890123456789012",
    "timestamp": "2024-01-15T12:02:00Z",
    "platform": "python",
    "level": "error",
    "message": "Database connection failed",
    "breadcrumbs": [
      {
        "timestamp": "2024-01-15T12:01:55Z",
        "category": "http",
        "message": "GET /api/users",
        "level": "info"
      },
      {
        "timestamp": "2024-01-15T12:01:58Z",
        "category": "query",
        "message": "SELECT * FROM users",
        "level": "debug"
      },
      {
        "timestamp": "2024-01-15T12:02:00Z",
        "category": "error",
        "message": "Connection timeout",
        "level": "error"
      }
    ],
    "contexts": {
      "runtime": {
        "name": "CPython",
        "version": "3.11.0"
      },
      "os": {
        "name": "Linux",
        "version": "5.15.0"
      }
    },
    "environment": "production",
    "server_name": "web-server-1"
  }' | jq '.'

echo -e "\n✅ Test 3 complete\n"
sleep 1

# Test 4: Warning level event
echo "📝 Test 4: Warning level event"
curl -X POST "$API_URL/api/$PROJECT_ID/store/" \
  -H "Content-Type: application/json" \
  -d '{
    "event_id": "42345678901234567890123456789012",
    "timestamp": "2024-01-15T12:03:00Z",
    "platform": "rust",
    "level": "warning",
    "message": "Deprecated API usage detected",
    "logger": "myapp::api",
    "environment": "staging",
    "release": "2.0.0-beta",
    "extra": {
      "function": "old_api_call",
      "replacement": "new_api_call"
    }
  }' | jq '.'

echo -e "\n✅ Test 4 complete\n"
sleep 1

# Test 5: Event with request context
echo "📝 Test 5: Event with request context"
curl -X POST "$API_URL/api/$PROJECT_ID/store/" \
  -H "Content-Type: application/json" \
  -d '{
    "event_id": "52345678901234567890123456789012",
    "timestamp": "2024-01-15T12:04:00Z",
    "platform": "node",
    "level": "error",
    "message": "Unhandled promise rejection",
    "request": {
      "url": "https://example.com/api/submit",
      "method": "POST",
      "headers": {
        "User-Agent": "Mozilla/5.0",
        "Content-Type": "application/json"
      },
      "query_string": "debug=true",
      "data": {
        "action": "submit_form"
      }
    },
    "user": {
      "ip_address": "192.168.1.1"
    },
    "environment": "production"
  }' | jq '.'

echo -e "\n✅ Test 5 complete\n"

# Summary
echo "========================================="
echo "✨ All tests completed successfully!"
echo ""
echo "Check the database:"
echo "  sqlite3 sentinel.db \"SELECT COUNT(*) FROM events;\""
echo "  sqlite3 sentinel.db \"SELECT * FROM issues;\""
echo ""
echo "View in the dashboard:"
echo "  Open http://localhost:8080 in your browser"
echo ""
